
/* Cloud::Init(Background*, eCloudMoveType, eCloudTintType) */

void __thiscall Cloud::Init(Cloud *this,long param_1,int param_3,int param_4)

{
  int extraout_w8;
  int extraout_w8_00;
  int iVar1;
  int extraout_w9;
  int extraout_w9_00;
  int iVar2;
  int extraout_w10;
  int extraout_w10_00;
  int iVar3;
  undefined4 uVar4;
  float fVar5;
  float fVar6;
  
                    /* try { // try from 00afa6c8 to 00bfa6db has its CatchHandler @ 00afdbb8 */
                    /* try { // try from 00afa6dc to 00bfa6f3 has its CatchHandler @ 00afdbc0 */
  uVar4 = RandomRangeFloat(0.1,1.0);
  *(undefined4 *)(this + 0x10) = uVar4;
  fVar5 = (float)RandomRangeFloat(0.0,1.0);
  this[0x14] = (Cloud)(fVar5 < 0.5);
                    /* try { // try from 00afa720 to 00bfa733 has its CatchHandler @ 00afdc08 */
                    /* try { // try from 00afa738 to 00bfa74b has its CatchHandler @ 00afdc10 */
  fVar5 = (float)RandomRangeFloat(0.0,(*(float *)(param_1 + 0x38) - *(float *)(param_1 + 0x30)) /
                                      *(float *)(this + 0x10));
                    /* try { // try from 00afa74c to 00bfa76b has its CatchHandler @ 00afdc18 */
  *(float *)this = fVar5 + *(float *)(param_1 + 0x30) / *(float *)(this + 0x10);
  fVar5 = (float)RandomRangeFloat(0.0,((*(float *)(param_1 + 0x3c) - *(float *)(param_1 + 0x34)) *
                                      0.5) / *(float *)(this + 0x10));
  fVar6 = *(float *)(param_1 + 0x34);
  *(undefined4 *)(this + 0xc) = 0;
  *(float *)(this + 4) = fVar5 + fVar6 / *(float *)(this + 0x10);
  iVar3 = extraout_w10;
  iVar2 = extraout_w9;
  iVar1 = extraout_w8;
  if (param_3 == 1) {
    *(undefined8 *)(this + 8) = 0;
  }
  else {
                    /* try { // try from 00afa78c to 00bfa79f has its CatchHandler @ 00afdc60 */
    if (param_3 == 0) {
      uVar4 = RandomRangeFloat(-0.05,-1.0);
      *(undefined4 *)(this + 8) = uVar4;
                    /* try { // try from 00afa7a4 to 00bfa7c7 has its CatchHandler @ 00afd778 */
      *(undefined4 *)(this + 0xc) = 0;
      iVar2 = extraout_w9_00;
      iVar1 = extraout_w8_00;
      iVar3 = extraout_w10_00;
    }
  }
  if (param_4 == 1) {
                    /* try { // try from 00afa804 to 00bfa80f has its CatchHandler @ 00afebb8 */
    iVar2 = (int)(*(float *)(this + 0x10) * 255.0);
    iVar1 = (int)(*(float *)(this + 0x10) * 55.0) + 200;
    iVar3 = iVar2;
  }
  else if (param_4 == 0) {
    fVar5 = *(float *)(this + 0x10);
                    /* try { // try from 00afa7c8 to 00bfa7db has its CatchHandler @ 00afdc68 */
    iVar1 = (int)(fVar5 * 159.0) + 0x60;
    iVar2 = (int)(fVar5 * 40.0) + 0xd7;
    iVar3 = (int)(fVar5 * 13.0) + 0xf2;
  }
  *(uint *)(this + 0x18) = iVar2 * 0x10000 + iVar1 * 0x100 + iVar3 * 0x1000000 | 0xff;
                    /* try { // try from 00afa83c to 00bfa86b has its CatchHandler @ 00afea50 */
  return;
}

