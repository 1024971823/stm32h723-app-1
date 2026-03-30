/* STM32H723VGT6 内存布局 */
MEMORY
{
    /* Flash: 1MB */
    FLASH  (rx)  : ORIGIN = 0x08000000, LENGTH = 1024K

    /* DTCM RAM: 128KB - 用作主栈和快速访问数据 */
    DTCM   (rwx) : ORIGIN = 0x20000000, LENGTH = 128K

    /* AXI SRAM (D1 域): 320KB - 主 RAM */
    RAM    (rwx) : ORIGIN = 0x24000000, LENGTH = 320K

    /* SRAM1 (D2 域): 16KB */
    SRAM1  (rwx) : ORIGIN = 0x30000000, LENGTH = 16K

    /* SRAM2 (D2 域): 16KB */
    SRAM2  (rwx) : ORIGIN = 0x30004000, LENGTH = 16K

    /* SRAM4 (D3 域): 16KB */
    SRAM4  (rwx) : ORIGIN = 0x38000000, LENGTH = 16K

    /* ITCM: 64KB - 可用于高速执行代码 */
    ITCM   (rwx) : ORIGIN = 0x00000000, LENGTH = 64K
}

/* 栈放在 DTCM（最快的 RAM，零等待） */
_stack_start = ORIGIN(DTCM) + LENGTH(DTCM);
