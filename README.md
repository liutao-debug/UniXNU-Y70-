# NativeMetal

[简体中文](#zh-cn) · [English](#en)

<a id="zh-cn"></a>

## 简体中文

NativeMetal 是 UniXNU 的原生 **Metal → Adreno 740/750** GPU 驱动，用于 macOS 27 和 iOS/iPadOS 27，不依赖 `metal2vulkan`、Vulkan/Turnip 或 `libLLVM`。

- **处理链路**：`objc/NativeAdrenoMetalV2` → `cpp/air-to-nir`（直接将 AIR 2.9 编译为 NIR，再编译为 IR3，使用原子写入的 v3 磁盘缓存）→ `rust/metal-plan` → `cpp/pm4-a740` → `rust/backend-xnu-adreno` → `UniXNU/Adreno740`。
- **主线功能**：支持 16 KiB/4 KiB CPU 页与 4 KiB GPU IOVA 混用（2 MiB / 64 KiB 对齐）、Method 21 `SubmitManifestFlex`、UBWC 4.0 的 DPU 直接扫描输出及配套缓冲区扫描输出、WindowServer/backboardd 的 120 Hz 异步帧节奏控制；arm64e 构建使用 `tools/rust_arm64e_pac.cpp`。

构建与接口见[驱动文档](https://unixnu.com/drivers/native-metal)，组件源码与依赖见[组件目录](https://unixnu.com/reference/components)。

### 联想拯救者 Y70 新一代适配（开发中）

目标设备为 XT2611-1（骁龙 8 Gen 5 / SM8845、Adreno 829），沿用 `AIR → NIR → IR3 → Gen8 PM4` 原生路线。主机侧已验证着色器编译样例、主要描述符打包、部分 Gen8 命令编码，以及 UBWC6 元数据布局和清零命令编码。UBWC6 纹理分配和外部导入尚未开放；Y70 真机上的 GPU 启动、计算、渲染和 UBWC6 清零效果均未验证。此分支不是可直接刷入的发布版本。

真机诊断见下方 [Y70 读回测试](#y70-readback)。该诊断只使用临时测试缓冲区，不开放正式 UBWC6 分配或导入。

<a id="en"></a>

## English

Mainline native **Metal -> Adreno 740/750** GPU driver for UniXNU on macOS 27 and iOS/iPadOS 27, with zero `metal2vulkan`, Vulkan/Turnip, or `libLLVM` dependency.

- **Pipeline**: `objc/NativeAdrenoMetalV2` -> `cpp/air-to-nir` (direct AIR 2.9 -> NIR -> IR3 + atomic v3 disk cache) -> `rust/metal-plan` -> `cpp/pm4-a740` -> `rust/backend-xnu-adreno` -> `UniXNU/Adreno740`.
- **Capabilities**: Hybrid 16 KiB/4 KiB CPU + 4 KiB GPU IOVA (2 MiB / 64 KiB aligned), Method 21 `SubmitManifestFlex`, UBWC 4.0 direct/companion DPU scanout, 120 Hz async WindowServer/backboardd pacing, and `tools/rust_arm64e_pac.cpp` for arm64e builds.

Build and interface details: [documentation](https://unixnu.com/drivers/native-metal). Component sources and dependencies: [catalog](https://unixnu.com/reference/components).

### Lenovo Legion Y70 port (work in progress)

The target is the new-generation Lenovo Legion Y70 (XT2611-1, Snapdragon 8 Gen 5 / SM8845, Adreno 829). The port uses the native `AIR → NIR → IR3 → Gen8 PM4` pipeline. Host-side checks cover shader compilation samples, key descriptor formats, selected Gen8 command encodings, and UBWC6 metadata layout and clear packet encoding. UBWC6 texture allocation and external imports are not enabled. GPU bring-up, compute, rendering, and UBWC6 clearing have not been verified on the Y70. This branch is not a flashable release.

<a id="y70-readback"></a>

### Y70 读回测试 / Y70 readback diagnostic

前提：Y70 已启动可用的 UniXNU 测试系统，A829 驱动已通过最小命令提交测试，且测试终端可正常访问 NativeAdreno IOKit 服务。以下命令仅构建诊断程序，不刷机、不安装，也不开放 UBWC6 功能。

Prerequisites: boot a UniXNU test image on the Y70, verify that a minimal A829 submission completes, and use a test shell with access to the NativeAdreno IOKit service. The build command does not flash or install anything, or enable UBWC6 in production.

```sh
rustup +stable target add aarch64-apple-ios
SDKROOT="$(xcrun --sdk iphoneos --show-sdk-path)" IPHONEOS_DEPLOYMENT_TARGET=17.0 \
  cargo +stable build -p harness-host --bin nm-harness --target aarch64-apple-ios
```

通过现有测试镜像的部署方式将 `target/aarch64-apple-ios/debug/nm-harness` 放到测试终端可执行的位置，然后在设备上运行：

Deploy `target/aarch64-apple-ios/debug/nm-harness` using the test image's existing deployment procedure, then run on the device:

```sh
./nm-harness --a829-ubwc6-readback --run-hardware-test
```

只有收到完成回执、无新增 GPU 故障或挂起，且逐字节确认 24,576 字节元数据全为零、73,728 字节像素区及其填充和两端共 8,192 字节保护区均不变，才会打印 `PASS A829 UBWC6`。记录设备型号、测试镜像版本、NativeMetal 提交和完整输出；主机编译和单测不等于真机通过。

`PASS A829 UBWC6` requires a completed fence, no new GPU faults or suspends, all 24,576 metadata bytes zero, and all 73,728 pixel-plane bytes (including padding) and 8,192 guard bytes unchanged. Record the device model, test image version, NativeMetal commit, and full output. A host build or unit-test pass is not a hardware result.
