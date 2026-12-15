
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Harvest::DrawFence(int, CL_Vec2<float>) */

void __thiscall Background_Harvest::DrawFence(Background_Harvest *this,int param_1,float *param_3)

{
  long lVar1;
  uint uVar2;
  Background_Harvest *pBVar3;
  float *pfVar4;
  float fVar5;
  float fVar6;
  float fVar7;
  float fVar8;
  float fVar9;
  float fVar10;
  float fVar11;
  float local_88;
  float fStack_84;
  float local_80;
  float fStack_7c;
  long local_78;
  
  lVar1 = ___stack_chk_guard;
                    /* try { // try from 00b01458 to 00c01477 has its CatchHandler @ 00b02b2c */
                    /* try { // try from 00b01478 to 00c0148b has its CatchHandler @ 00b03330 */
  local_78 = ___stack_chk_guard;
  fVar9 = 0.25;
                    /* try { // try from 00b014b4 to 00c014bf has its CatchHandler @ 00b036ec */
  if (param_1 != 0) {
    fVar9 = 0.125;
  }
  fVar7 = *(float *)(this + 0x20);
  fVar10 = *(float *)(this + 0x24);
  fVar6 = *(float *)(&DAT_01127668 + (ulong)(param_1 == 1) * 4);
  fVar11 = fVar7 * 0.0009765625;
                    /* try { // try from 00b014ec to 00c0151b has its CatchHandler @ 00b03654 */
  fVar5 = (float)(int)((float)(param_1 + 1) * -0.2 * *param_3 * *(float *)(this + 0x28));
  do {
    fVar8 = fVar5;
    fVar5 = fVar6 * fVar11 + fVar8;
  } while (fVar5 < 0.0);
  fVar9 = (fVar10 + 2.0) - fVar10 * fVar9;
  if (fVar8 <= fVar7) {
    do {
      if (param_1 == 0) {
                    /* try { // try from 00b01540 to 00c01553 has its CatchHandler @ 00b02b64 */
        pfVar4 = &local_80;
        pBVar3 = this + 0x160;
        local_80 = fVar11;
        fStack_7c = fVar11;
      }
      else {
                    /* try { // try from 00b0152c to 00c0153f has its CatchHandler @ 00b033c4 */
        pfVar4 = &local_88;
        pBVar3 = this + 0x1c0;
        local_88 = fVar11;
        fStack_84 = fVar11;
      }
                    /* try { // try from 00b01564 to 00c0158f has its CatchHandler @ 00b0291c */
      Surface::BlitScaled(fVar8,fVar9,0,pBVar3,pfVar4,4,0xffffffff,0);
      fVar8 = fVar6 * fVar11 + fVar8;
    } while (fVar8 <= fVar7);
  }
  if (param_1 == 0) {
    uVar2 = 0xff;
  }
  else {
    uVar2 = 0xc1810ff;
  }
  DrawFilledRect(0.0,fVar9 - fVar11,fVar7,fVar10 - fVar9,uVar2);
                    /* try { // try from 00b015a0 to 00c015b3 has its CatchHandler @ 00b0343c */
  if (lVar1 == local_78) {
                    /* try { // try from 00b015b4 to 00c015eb has its CatchHandler @ 00b02c44 */
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}

