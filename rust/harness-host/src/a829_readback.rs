// SPDX-License-Identifier: BSD-2-Clause-Patent
//! Explicit hardware diagnostic; does not create or import a UBWC texture.

use backend_xnu_adreno::{XnuAdrenoBackend, transport::iokit::IoKitAdrenoTransport};
use metal_plan::{GpuBackendPrimitives, ResourceAllocRequest, compute_a829_ubwc6_layout};
use native_metal_schema::{
    ADRENO829_CHIP_ID, CoherencyMode, ImageLayout, NmVisibilityContract, PixelFormat, ResourceKind,
};
use std::ffi::{c_char, c_void};

#[link(name = "IOKit", kind = "framework")]
unsafe extern "C" {
    fn IOServiceMatching(name: *const c_char) -> *mut c_void;
    fn IOServiceGetMatchingService(port: u32, matching: *mut c_void) -> u32;
    fn IOObjectRelease(object: u32) -> i32;
}
unsafe extern "C" {
    fn nm_harness_a829_clear(
        va: u64,
        bo_bytes: u64,
        metadata_bytes: u64,
        out: *mut u32,
        capacity: usize,
    ) -> usize;
}

const GUARD: usize = 4096;
const TIMEOUT_NS: u64 = 5_000_000_000;

fn verify(expected: &[u8], actual: &[u8], begin: usize, end: usize) -> Result<(), String> {
    if actual.len() != expected.len() || begin >= end || end > expected.len() {
        return Err("invalid readback bounds or length".into());
    }
    for (i, (&before, &after)) in expected.iter().zip(actual).enumerate() {
        let metadata = (begin..end).contains(&i);
        let want = if metadata { 0 } else { before };
        if after != want {
            let region = if metadata {
                "metadata"
            } else {
                "pixel or guard"
            };
            return Err(format!(
                "{region} mismatch at BO byte {i:#x}: {after:#04x}, expected {want:#04x}"
            ));
        }
    }
    Ok(())
}

pub fn run() -> Result<(), String> {
    // IOServiceGetMatchingService consumes the dictionary; release the service
    // reference after open (the user-client connection is independently owned).
    let service = unsafe {
        let matching = IOServiceMatching(c"AGXAccelerator".as_ptr());
        if matching.is_null() {
            return Err("cannot create accelerator match".into());
        }
        IOServiceGetMatchingService(0, matching)
    };
    if service == 0 {
        return Err("AGXAccelerator not found; boot the UniXNU test image first".into());
    }
    let transport = IoKitAdrenoTransport::open(service);
    unsafe {
        IOObjectRelease(service);
    }
    let mut backend = XnuAdrenoBackend::new(transport.map_err(|e| format!("open: {e:?}"))?, 1)
        .map_err(|e| format!("backend: {e:?}"))?;
    let info = backend.device_info();
    if info.chip_id != ADRENO829_CHIP_ID || info.ubwc_version != 6 {
        return Err(format!(
            "expected A829 UBWC6, got chip {:#x} UBWC{}",
            info.chip_id, info.ubwc_version
        ));
    }
    let layout = compute_a829_ubwc6_layout(65, 33, PixelFormat::Rgba8Unorm as u16, 1, 5, 2)
        .ok_or("cannot compute test layout")?;
    let metadata = layout
        .metadata_clear_bytes()
        .ok_or("invalid metadata bounds")? as usize;
    let total = layout.total_bo_bytes as usize + 2 * GUARD;
    let baseline = backend
        .poll_status()
        .map_err(|e| format!("initial status: {e:?}"))?;
    let generation = backend.address_space_generation();
    let bo = backend
        .allocate_or_import(&ResourceAllocRequest {
            kind: ResourceKind::Buffer as u16,
            size_bytes: total as u64,
            align_bytes: GUARD as u32,
            layout: ImageLayout::Linear as u16,
            pixel_format: PixelFormat::None as u16,
            width: 0,
            height: 0,
            stride_bytes: 0,
            external_handle: None,
            visibility: NmVisibilityContract {
                coherency_mode: CoherencyMode::OwnedCoherent as u32,
                cpu_access_mask: 3,
                gpu_access_mask: 3,
                capability_flags: 0,
            },
        })
        .map_err(|e| format!("allocate scratch BO: {e:?}"))?;
    let mut initial: Vec<u8> = (0..total).map(|i| (i % 251 + 1) as u8).collect();
    initial[GUARD..GUARD + metadata].fill(0xa5);
    backend
        .write_bo(bo.token, 0, &initial)
        .map_err(|e| format!("seed BO: {e:?}"))?;
    backend
        .make_gpu_visible(bo.token)
        .map_err(|e| format!("CPU to GPU sync: {e:?}"))?;
    let mut words = [0u32; 256];
    let count = unsafe {
        nm_harness_a829_clear(
            bo.gpu_addr.va + GUARD as u64,
            layout.total_bo_bytes,
            metadata as u64,
            words.as_mut_ptr(),
            words.len(),
        )
    };
    if count == 0 || count > words.len() {
        return Err("clear PM4 encoding failed".into());
    }
    // On submit/wait error, let backend Drop close the queue before releasing
    // its BOs. Never explicitly unmap or recycle a possibly in-flight scratch BO.
    let fence = backend
        .submit_ibs(&[&words[..count]], None, TIMEOUT_NS)
        .map_err(|e| format!("submit clear: {e:?}"))?;
    if !backend
        .wait(fence, TIMEOUT_NS)
        .map_err(|e| format!("wait for clear: {e:?}"))?
    {
        return Err("clear fence not completed".into());
    }
    let status = backend
        .poll_status()
        .map_err(|e| format!("final status: {e:?}"))?;
    if status.faults != baseline.faults
        || status.suspends != baseline.suspends
        || backend.address_space_generation() != generation
    {
        return Err("GPU fault, suspend, or address-space change during test".into());
    }
    backend
        .make_cpu_visible(bo.token)
        .map_err(|e| format!("GPU to CPU sync: {e:?}"))?;
    let actual = backend
        .read_bo(bo.token, 0, total)
        .map_err(|e| format!("read BO: {e:?}"))?;
    verify(&initial, &actual, GUARD, GUARD + metadata)?;
    backend
        .retire(fence)
        .map_err(|e| format!("retire: {e:?}"))?;
    backend
        .free_bo(bo.token)
        .map_err(|e| format!("free scratch BO: {e:?}"))?;
    println!(
        "PASS A829 UBWC6: {metadata} metadata bytes zero, {} pixel/padding bytes and {} guard bytes unchanged; fence {}",
        layout.total_bo_bytes - metadata as u64,
        2 * GUARD,
        fence.value
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::verify;

    #[test]
    fn check_metadata_and_both_guard_boundaries() {
        let seed = [1, 2, 3, 4, 5, 6];
        let cleared = [1, 0, 0, 4, 5, 6];
        assert!(verify(&seed, &cleared, 1, 3).is_ok());
        for i in 0..seed.len() {
            let mut damaged = cleared;
            damaged[i] ^= 0xff;
            assert!(verify(&seed, &damaged, 1, 3).is_err());
        }
        assert!(verify(&seed, &cleared[..5], 1, 3).is_err());
    }
}
