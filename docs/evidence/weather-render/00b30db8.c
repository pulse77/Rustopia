
/* Background_Pineapple::ConvertToValidSky(unsigned int, bool) */

uint Background_Pineapple::ConvertToValidSky(uint param_1,bool param_2)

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
  if (param_2) {
    uVar2 = uVar2 ^ 0xff;
    uVar3 = uVar3 ^ 0xff;
                    /* try { // try from 00b30dd0 to 00c30dff has its CatchHandler @ 00b31f20 */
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
    uVar5 = 0x14;
    if (uVar3 == 0) {
      uVar5 = uVar3;
    }
    uVar4 = 0x14;
    if (uVar1 == 0) {
      uVar4 = uVar1;
    }
                    /* try { // try from 00b30e10 to 00c30e23 has its CatchHandler @ 00b31de4 */
    if ((uVar6 == uVar5) != uVar4) {
      uVar6 = 0x14;
      uVar5 = 0x14;
      uVar4 = 0x14;
    }
  }
                    /* try { // try from 00b30e24 to 00c30e67 has its CatchHandler @ 00b319dc */
  return uVar6 << 8 | uVar5 << 0x10 | uVar4 << 0x18 | 0xff;
}

