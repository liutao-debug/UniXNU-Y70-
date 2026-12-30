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

<a id="en"></a>

## English

Mainline native **Metal -> Adreno 740/750** GPU driver for UniXNU on macOS 27 and iOS/iPadOS 27, with zero `metal2vulkan`, Vulkan/Turnip, or `libLLVM` dependency.

- **Pipeline**: `objc/NativeAdrenoMetalV2` -> `cpp/air-to-nir` (direct AIR 2.9 -> NIR -> IR3 + atomic v3 disk cache) -> `rust/metal-plan` -> `cpp/pm4-a740` -> `rust/backend-xnu-adreno` -> `UniXNU/Adreno740`.
- **Capabilities**: Hybrid 16 KiB/4 KiB CPU + 4 KiB GPU IOVA (2 MiB / 64 KiB aligned), Method 21 `SubmitManifestFlex`, UBWC 4.0 direct/companion DPU scanout, 120 Hz async WindowServer/backboardd pacing, and `tools/rust_arm64e_pac.cpp` for arm64e builds.

Build and interface details: [documentation](https://unixnu.com/drivers/native-metal). Component sources and dependencies: [catalog](https://unixnu.com/reference/components).

### Lenovo Legion Y70 port (work in progress)

The target is the new-generation Lenovo Legion Y70 (XT2611-1, Snapdragon 8 Gen 5 / SM8845, Adreno 829). The port uses the native `AIR → NIR → IR3 → Gen8 PM4` pipeline. Host-side checks cover shader compilation samples, key descriptor formats, selected Gen8 command encodings, and UBWC6 metadata layout and clear packet encoding. UBWC6 texture allocation and external imports are not enabled. GPU bring-up, compute, rendering, and UBWC6 clearing have not been verified on the Y70. This branch is not a flashable release.
