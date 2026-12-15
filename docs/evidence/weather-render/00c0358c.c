
/* DigitalRainString::DigitalRainString() */

void __thiscall DigitalRainString::DigitalRainString(DigitalRainString *this)

{
  *(undefined8 *)(this + 0x20) = 0;
  *(undefined8 *)(this + 0x28) = 0;
                    /* catch() { ... } // from try @ 00c02d8c with catch @ 00c03594 */
  *(undefined4 *)(this + 0x10) = 0xffffffff;
  *(undefined8 *)(this + 0x18) = 0;
                    /* catch() { ... } // from try @ 00c02da0 with catch @ 00c0359c */
  return;
}

