
/* Background_Pineapple::ConvertToValidSky(unsigned int) */

uint __thiscall Background_Pineapple::ConvertToValidSky(Background_Pineapple *this,uint param_1)

{
  uint uVar1;
  uint uVar2;
  uint uVar3;
  uint uVar4;
  uint uVar5;
  uint uVar6;
  
  uVar2 = param_1 >> 8 & 0xff;
  uVar3 = param_1 >> 0x10 & 0xff;
  uVar1 = param_1 >> 0x18;
  if (this[0xa2] != (Background_Pineapple)0x0) {
    uVar2 = uVar2 ^ 0xff;
    uVar3 = uVar3 ^ 0xff;
    uVar1 = uVar1 ^ 0xff;
  }
  uVar6 = uVar2;
  uVar5 = uVar3;
  uVar4 = uVar1;
  if (((uVar2 < 0x14) && (uVar3 < 0x14)) && (uVar1 < 0x14)) {
    uVar6 = 0x14;
    if (uVar2 == 0) {
      uVar6 = uVar2;
    }
                    /* try { // try from 00b30bdc to 00c30bfb has its CatchHandler @ 00b316b0 */
    uVar5 = 0x14;
    if (uVar3 == 0) {
      uVar5 = uVar3;
    }
    uVar4 = 0x14;
    if (uVar1 == 0) {
      uVar4 = uVar1;
    }
    if ((uVar6 == uVar5) != uVar4) {
      uVar6 = 0x14;
                    /* try { // try from 00b30bfc to 00c30c03 has its CatchHandler @ 00b31c9c */
      uVar5 = 0x14;
      uVar4 = 0x14;
    }
  }
                    /* try { // try from 00b30c04 to 00c30c13 has its CatchHandler @ 00b316b0 */
                    /* try { // try from 00b30c14 to 00c30c27 has its CatchHandler @ 00b31cac */
  return uVar6 << 8 | uVar5 << 0x10 | uVar4 << 0x18 | 0xff;
}

