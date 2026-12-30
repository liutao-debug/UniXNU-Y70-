# Adreno740

Native XNU kernel GPU driver for Qualcomm Adreno 740 (SM8550).

- Supports hybrid **16 KiB CPU + 4 KiB GPU** page tables alongside optional 4 KiB CPU mode (`ArmSmmu4K`).
- Implements two-ring priority scheduling with context-switch preemption recovery (`rearm()`), Method 21 `SubmitManifestFlex`, Method 5 scoped host imports, lock-free BO import preparation, bounded hang-snapshot IB scanning, and bidirectional GPU/DPU scanout sync hooks (`NativeAdrenoScanoutSync.h`).
- Pairs with [UniXNU/NativeMetal](https://github.com/UniXNU/NativeMetal) as the mainline userspace Metal frontend.

Build and interface details: [documentation](https://unixnu.com/drivers/adreno740). Component sources and dependencies: [catalog](https://unixnu.com/reference/components).

## A829 diagnostic / A829 诊断

`NativeAdrenoA829SmokeRing` is an internal diagnostic for an already initialized A829 primary ring. It submits a fixed idle wait and timestamp write, and polls the GPU-written fence page. The host ring test covers publication order, wraparound, pending fences, and I/O failures. It does not start the Y70 GPU or enable a user client, interrupts, or UBWC6 allocation/import.

`NativeAdrenoA829SmokeRing` 仅用于已初始化的 A829 主命令环：提交固定的空闲等待和时间戳写回命令，然后轮询 GPU 写回的完成回执。主机测试覆盖命令发布顺序、环回绕、回执未到和 I/O 故障。本诊断不会启动 Y70 GPU，也不开放用户态提交、中断或 UBWC6 分配与导入。
