//! DM-MC02 达妙开发板 Rust BSP — STM32H723VGT6
//!
//! 板载硬件资源 (参考 DM-MC02 原理图):
//!   MCU:    STM32H723VGT6 (Cortex-M7F, 最高 550MHz, LQFP100)
//!   HSE:    8MHz 外部晶振
//!   LED:    PE3 (板载状态指示灯, 低电平点亮)
//!   USART1: PA9(TX) / PA10(RX) — 调试串口 (115200 8N1)
//!   FDCAN1: PD0(RX) / PD1(TX) — 达妙电机 CAN 总线 (1Mbps)
//!   FDCAN2: PB5(RX) / PB6(TX) — 辅助 CAN 总线
//!   SPI1:   PA5(SCK) / PA6(MISO) / PA7(MOSI) — IMU 传感器接口
//!   USB:    PA11(DM) / PA12(DP) — USB FS
//!
//! 功能演示: 系统时钟初始化 → LED 闪烁 → 串口输出

#![no_std]
#![no_main]

use panic_halt as _;

use core::fmt::Write;
use cortex_m_rt::entry;
use stm32h7xx_hal::{pac, prelude::*};

#[entry]
fn main() -> ! {
    // 获取 MCU 外设和 Cortex-M 核心外设
    let dp = pac::Peripherals::take().unwrap();
    let cp = cortex_m::Peripherals::take().unwrap();

    // ══════════════════════════════════════════════
    //  电源配置
    // ══════════════════════════════════════════════
    // VOS0: 最高电压档位，允许 SYSCLK > 480MHz
    let pwr = dp.PWR.constrain();
    let pwrcfg = pwr.vos0(&dp.SYSCFG).freeze();

    // ══════════════════════════════════════════════
    //  时钟树配置  (8MHz HSE → 520MHz SYSCLK)
    // ══════════════════════════════════════════════
    // DM-MC02 板载 8MHz HSE 晶振
    // PLL1: HSE 8MHz → SYSCLK 520MHz (VOS0 下稳定运行)
    // HCLK = 260MHz, APB1/APB2 = 130MHz (默认 HCLK/2)
    let rcc = dp.RCC.constrain();
    let ccdr = rcc
        .use_hse(8.MHz())       // DM-MC02: 8MHz 外部高速晶振
        .sys_ck(520.MHz())      // 系统时钟 520MHz
        .hclk(260.MHz())        // AHB 总线时钟
        .pll1_strategy(stm32h7xx_hal::rcc::PllConfigStrategy::Iterative)
        .freeze(pwrcfg, &dp.SYSCFG);

    // ══════════════════════════════════════════════
    //  GPIO 初始化
    // ══════════════════════════════════════════════
    let gpioa = dp.GPIOA.split(ccdr.peripheral.GPIOA);
    let gpioe = dp.GPIOE.split(ccdr.peripheral.GPIOE);

    // LED — PE3 推挽输出 (DM-MC02 板载状态灯)
    let mut led = gpioe.pe3.into_push_pull_output();

    // ══════════════════════════════════════════════
    //  USART1 调试串口 (115200 8N1)
    // ══════════════════════════════════════════════
    // DM-MC02: PA9(TX, AF7) / PA10(RX, AF7)
    let tx_pin = gpioa.pa9.into_alternate::<7>();
    let rx_pin = gpioa.pa10.into_alternate::<7>();

    let serial = dp
        .USART1
        .serial(
            (tx_pin, rx_pin),
            115_200.Hz(),   // 波特率 115200 bps
            ccdr.peripheral.USART1,
            &ccdr.clocks,
        )
        .unwrap();

    let (mut tx, _rx) = serial.split();

    // 启动横幅
    let _ = writeln!(tx, "\r\n");
    let _ = writeln!(tx, "╔══════════════════════════════════════╗");
    let _ = writeln!(tx, "║  DM-MC02 达妙开发板 Rust BSP v0.1   ║");
    let _ = writeln!(tx, "║  MCU: STM32H723VGT6 @ 520MHz        ║");
    let _ = writeln!(tx, "║  HCLK: 260MHz  |  HSE: 8MHz         ║");
    let _ = writeln!(tx, "╚══════════════════════════════════════╝");
    let _ = writeln!(tx, "");

    // ══════════════════════════════════════════════
    //  FDCAN 配置 (达妙电机 CAN 通讯) — 按需启用
    // ══════════════════════════════════════════════
    // 如需与达妙电机通讯，取消以下注释:
    //
    // let gpiod = dp.GPIOD.split(ccdr.peripheral.GPIOD);
    // let fdcan1_rx = gpiod.pd0.into_alternate::<9>();  // FDCAN1_RX
    // let fdcan1_tx = gpiod.pd1.into_alternate::<9>();  // FDCAN1_TX
    //
    // // 配置 FDCAN1 — 1Mbps 标准 CAN (达妙电机默认波特率)
    // use stm32h7xx_hal::can::FdCan;
    // let mut can1 = dp.FDCAN1.fdcan(fdcan1_tx, fdcan1_rx, ccdr.peripheral.FDCAN);
    //
    // // FDCAN2 辅助总线 (PB5/PB6)
    // let gpiob = dp.GPIOB.split(ccdr.peripheral.GPIOB);
    // let fdcan2_rx = gpiob.pb5.into_alternate::<9>();
    // let fdcan2_tx = gpiob.pb6.into_alternate::<9>();

    // ══════════════════════════════════════════════
    //  SysTick 延时
    // ══════════════════════════════════════════════
    let mut delay = cp.SYST.delay(ccdr.clocks);

    // ══════════════════════════════════════════════
    //  主循环: LED 闪烁 + 串口心跳
    // ══════════════════════════════════════════════
    let _ = writeln!(tx, "[INFO] 系统初始化完成，LED 闪烁中 (PE3, 1Hz)...\r");

    let mut count: u32 = 0;
    loop {
        led.set_high();
        let _ = writeln!(tx, "[{:>6}] LED ON", count);
        delay.delay_ms(500_u16);

        led.set_low();
        let _ = writeln!(tx, "[{:>6}] LED OFF", count);
        delay.delay_ms(500_u16);

        count = count.wrapping_add(1);
    }
}
