# STM32H723VGT6 Rust 嵌入式开发

基于 Rust 的 STM32H723VGT6 (Cortex-M7F @ 550MHz) 嵌入式开发模板。

## 芯片规格

| 参数 | 值 |
|------|------|
| 内核 | ARM Cortex-M7 + FPU + DSP |
| 最高频率 | 550 MHz |
| Flash | 1 MB |
| DTCM RAM | 128 KB |
| AXI SRAM | 320 KB |
| 封装 | LQFP100 |

## 环境搭建

### 1. 安装 Rust 工具链

```powershell
# 安装 rustup（如果尚未安装）
winget install Rustlang.Rustup

# 添加嵌入式编译目标（Cortex-M7 硬件浮点）
rustup target add thumbv7em-none-eabihf
```

### 2. 安装调试/烧录工具

**方式 A: probe-rs（推荐）**
```powershell
# 安装 probe-rs (支持 ST-Link, J-Link, CMSIS-DAP)
cargo install probe-rs-tools
```

**方式 B: OpenOCD + GDB**
```powershell
# 通过 scoop 或 choco 安装
scoop install openocd arm-none-eabi-gcc
# 或
choco install openocd gcc-arm-embedded
```

### 3. ST-Link 驱动

如果使用 ST-Link 调试器，安装驱动：
- 下载 [STM32 ST-LINK Utility](https://www.st.com/en/development-tools/stsw-link009.html) 中包含的驱动
- 或安装 [WinUSB 驱动](https://zadig.akeo.ie/)（probe-rs 推荐）

## 编译

```powershell
cargo build          # Debug 构建
cargo build --release  # Release 构建（启用 LTO）
```

## 烧录 & 运行

```powershell
# 使用 probe-rs 烧录并运行
cargo run

# 或手动烧录
probe-rs download --chip STM32H723VGTx target/thumbv7em-none-eabihf/debug/stm32h723-app
probe-rs reset --chip STM32H723VGTx
```

## 调试

### VS Code 调试（推荐）

安装 [probe-rs](https://marketplace.visualstudio.com/items?itemName=probe-rs.probe-rs-debugger) 扩展，然后在 `.vscode/launch.json` 中添加：

```json
{
    "version": "0.2.0",
    "configurations": [
        {
            "type": "probe-rs-debug",
            "request": "launch",
            "name": "probe-rs Debug",
            "cwd": "${workspaceFolder}",
            "chip": "STM32H723VGTx",
            "flashingConfig": {
                "flashingEnabled": true,
                "resetAfterFlashing": true,
                "haltAfterReset": true
            },
            "coreConfigs": [
                {
                    "coreIndex": 0,
                    "programBinary": "${workspaceFolder}/target/thumbv7em-none-eabihf/debug/stm32h723-app"
                }
            ]
        }
    ]
}
```

### GDB 调试

```powershell
# 终端 1: 启动 OpenOCD
openocd -f interface/stlink.cfg -f target/stm32h7x.cfg

# 终端 2: 启动 GDB
arm-none-eabi-gdb target/thumbv7em-none-eabihf/debug/stm32h723-app
# 在 GDB 中：
# (gdb) target remote :3333
# (gdb) monitor reset halt
# (gdb) load
# (gdb) continue
```

## 项目结构

```
stm32h723-app/
├── .cargo/
│   └── config.toml    # Cargo 构建配置（目标芯片、runner）
├── .vscode/
│   └── settings.json  # rust-analyzer 配置
├── src/
│   └── main.rs        # 主程序入口
├── build.rs           # 构建脚本（复制 memory.x）
├── Cargo.toml         # 依赖和项目配置
├── memory.x           # 链接器内存布局（Flash/RAM 地址）
└── README.md          # 本文件
```

## 常用外设示例

<details>
<summary>UART 串口输出</summary>

```rust
use stm32h7xx_hal::serial;

let tx = gpioa.pa9.into_alternate::<7>();
let rx = gpioa.pa10.into_alternate::<7>();

let mut uart = dp.USART1.serial(
    (tx, rx),
    serial::config::Config::new(115_200.bps()),
    ccdr.peripheral.USART1,
    &ccdr.clocks,
).unwrap();

// 发送数据
use core::fmt::Write;
writeln!(uart, "Hello from STM32H723!").unwrap();
```

</details>

<details>
<summary>SPI 配置</summary>

```rust
use stm32h7xx_hal::spi;

let sck = gpioa.pa5.into_alternate::<5>();
let miso = gpioa.pa6.into_alternate::<5>();
let mosi = gpioa.pa7.into_alternate::<5>();

let mut spi = dp.SPI1.spi(
    (sck, miso, mosi),
    spi::Config::new(spi::MODE_0),
    1.MHz(),
    ccdr.peripheral.SPI1,
    &ccdr.clocks,
);
```

</details>

<details>
<summary>I2C 配置</summary>

```rust
let scl = gpiob.pb8.into_alternate_open_drain::<4>();
let sda = gpiob.pb9.into_alternate_open_drain::<4>();

let mut i2c = dp.I2C1.i2c(
    (scl, sda),
    400.kHz(),
    ccdr.peripheral.I2C1,
    &ccdr.clocks,
);
```

</details>

<details>
<summary>ADC 采集</summary>

```rust
use stm32h7xx_hal::adc;

let mut adc1 = adc::Adc::adc1(
    dp.ADC1,
    4.MHz(),
    &mut delay,
    ccdr.peripheral.ADC12,
    &ccdr.clocks,
).enable();
adc1.set_resolution(adc::Resolution::SixteenBit);

let mut channel = gpioa.pa0.into_analog();
let reading: u32 = adc1.read(&mut channel).unwrap();
```

</details>

## 参考资源

- [stm32h7xx-hal 文档](https://docs.rs/stm32h7xx-hal)
- [stm32h7xx-hal 示例](https://github.com/stm32-rs/stm32h7xx-hal/tree/master/examples)
- [The Embedded Rust Book](https://docs.rust-embedded.org/book/)
- [STM32H723 数据手册](https://www.st.com/resource/en/datasheet/stm32h723vg.pdf)
- [STM32H723 参考手册 (RM0468)](https://www.st.com/resource/en/reference_manual/rm0468-stm32h723733-stm32h725735-and-stm32h730-value-line-advanced-armbased-32bit-mcus-stmicroelectronics.pdf)
- [probe-rs](https://probe.rs/)
