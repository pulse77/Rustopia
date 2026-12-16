/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Haze::Render(CL_Vec2<float>, float) */

void __thiscall Background_Haze::Render(float param_1,Background_Haze *this,float *param_3)

{
  bool bVar1;
  long lVar2;
  long lVar3;
  ulong uVar4;
  uint uVar5;
  float fVar6;
  float fVar7;
  float fVar8;
  float fVar9;
  float fVar10;
  CL_Rectf aCStack_c8 [16];
  float local_b8;
  float fStack_b4;
  CL_Rectf aCStack_b0 [16];
  float local_a0;
  float fStack_9c;
  long local_98;

  lVar2 = ___stack_chk_guard;
  local_98 = ___stack_chk_guard;
  GetScreenRect();
  DrawFilledRect(aCStack_b0,
                 (int)(*(float *)(this + 0xa0) * 128.0) * 0x10000 +
                 (int)(*(float *)(this + 0x9c) * 128.0) * 0x100 +
                 (int)(*(float *)(this + 0xa4) * 128.0) * 0x1000000 | 0xff);
  if (this[0x11d] != (Background_Haze)0x0) {
    fStack_b4 = *(float *)(this + 0x24) * 0.03125;
    local_b8 = *(float *)(this + 0x20) * 0.03125;
    Surface::BlitScaled(0,0,0,this + 0x180,&local_b8,0,0xffffffff,0);
  }
  if (0.1 < param_1) {
    uVar4 = *(ulong *)(this + 0x118);
    if ((int)uVar4 != 0) {
      uVar5 = 0;
      bVar1 = false;
      do {
        if ((!bVar1) && (((uint)(uVar4 >> 1) & 0x7fffffff) <= uVar5)) {
          if ((uVar4 >> 0x28 & 0xff) == 0) {
            bVar1 = false;
          }
          else {
            fVar10 = *(float *)(this + 0x20);
            fVar6 = *(float *)(this + 0x24);
                    /* try { // try from 00b2ca98 to 00c2caa3 has its CatchHandler @ 00b2d344 */
            fVar9 = fVar10 * 0.001953125;
            fVar7 = (float)(int)(*param_3 * -0.8 * *(float *)(this + 0x28));
            do {
              fVar8 = fVar7;
              fVar7 = fVar9 * 512.0 + fVar8;
            } while (fVar7 < 0.0);
                    /* try { // try from 00b2cab4 to 00c2cac7 has its CatchHandler @ 00b2d34c */
            if (fVar8 <= fVar10) {
              do {
                local_a0 = fVar9;
                fStack_9c = fVar9;
                    /* try { // try from 00b2cad4 to 00c2cae7 has its CatchHandler @ 00b2d354 */
                Surface::BlitScaled(fVar8,fVar6 + 2.0,0,this + 0x120,&local_a0,4,0xffffffff,0);
                fVar8 = fVar9 * 512.0 + fVar8;
              } while (fVar8 <= fVar10);
            }
                    /* try { // try from 00b2caf8 to 00c2cb0b has its CatchHandler @ 00b2d35c */
            bVar1 = true;
          }
        }
        if (*(char *)(*(long *)(this + 0x1e0) + (ulong)uVar5 * 0x38 + 0x29) == '\0') {
                    /* try { // try from 00b2cb18 to 00c2cb23 has its CatchHandler @ 00b2d364 */
          Haze::Render((Haze *)(*(long *)(this + 0x1e0) + (ulong)uVar5 * 0x38));
        }
        uVar4 = *(ulong *)(this + 0x118);
        uVar5 = uVar5 + 1;
      } while (uVar5 < (uint)uVar4);
    }
                    /* try { // try from 00b2cb34 to 00c2cb47 has its CatchHandler @ 00b2d36c */
    if (0 < (int)(*(float *)(this + 0x1c) * 255.0)) {
      GetScreenRect();
      DrawFilledRect(aCStack_c8,(int)(*(float *)(this + 0x1c) * 255.0) - 0x100);
      lVar3 = GetBaseApp();
      *(float *)(this + 0x1c) = *(float *)(this + 0x1c) + (float)*(int *)(lVar3 + 0x308) / -1000.0;
    }
  }
  if (lVar2 == local_98) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
