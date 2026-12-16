/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Jungle::Render(CL_Vec2<float>, float) */

void __thiscall Background_Jungle::Render(float param_1,Background_Jungle *this,float *param_3)

{
  long lVar1;
  long lVar2;
  long lVar3;
  Background_Jungle *pBVar4;
  long lVar5;
  Background_Jungle *pBVar6;
  long lVar7;
  long lVar8;
  float fVar9;
  float fVar10;
  float fVar11;
  float fVar12;
  CL_Rectf aCStack_f8 [16];
  undefined8 local_e8;
  float local_e0;
  float fStack_dc;
  undefined8 local_d8;
  float local_d0;
  float fStack_cc;
  float local_c8;
  float fStack_c4;
  float local_c0;
  float fStack_bc;
  float local_b8;
  float fStack_b4;
  float local_b0;
  float fStack_ac;
  CL_Rectf aCStack_a8 [16];
  long local_98;

  lVar1 = ___stack_chk_guard;
  local_98 = ___stack_chk_guard;
  GetScreenRect();
  DrawFilledRect(aCStack_a8,0xf2d760ff);
  if (0.1 < param_1) {
    GetScreenRect();
    lVar1 = *(long *)(this + 0xa0);
    fVar12 = (local_b0 - local_b8) / (fStack_ac - fStack_b4);
                    /* catch() { ... } // from try @ 00b1e018 with catch @ 00b1e120 */
    local_c0 = (local_b0 - local_b8) / (float)*(int *)(lVar1 + 0x20);
    fStack_bc = (fStack_ac - fStack_b4) / (float)*(int *)(lVar1 + 0x24);
    Surface::BlitScaled(0,0,0,lVar1,&local_c0,0,0xffffffff,0);
    fVar11 = *(float *)(this + 0x20) / (float)*(int *)(*(long *)(this + 0xa8) + 0x28);
    fVar9 = *(float *)(this + 0x1df4) +
            fVar11 * *(float *)(this + 0x1de0) * (*(float *)(this + 0x1dec) - *param_3);
    *(float *)(this + 0x1df4) = fVar9;
                    /* try { // try from 00b1e1a4 to 00c1e1d7 has its CatchHandler @ 00b1e1a4
                       catch() { ... } // from try @ 00b1e1a4 with catch @ 00b1e1a4
                       catch() { ... } // from try @ 00b1e1fc with catch @ 00b1e1a4
                       catch() { ... } // from try @ 00b1e27c with catch @ 00b1e1a4
                       catch() { ... } // from try @ 00b1e47c with catch @ 00b1e1a4
                       catch() { ... } // from try @ 00b1e94c with catch @ 00b1e1a4 */
    fVar10 = *(float *)(this + 0x1f78) +
             *(float *)(this + 0x1de0) * 0.25 * (*(float *)(this + 0x1df0) - param_3[1]);
    local_c8 = fVar12 * fVar11 * 2.5;
    fStack_c4 = (fVar11 / fVar12) * 1.5 * 2.5;
    *(float *)(this + 0x1f78) = fVar10;
                    /* try { // try from 00b1e1d8 to 00c1e1eb has its CatchHandler @ 00b1f018 */
                    /* try { // try from 00b1e1ec to 00c1e1fb has its CatchHandler @ 00b1f020 */
    Surface::BlitScaled(fVar9,fVar10 - fVar11 * 128.0,0,*(long *)(this + 0xa8),&local_c8,0,
                        0xffffffff,0);
                    /* try { // try from 00b1e1fc to 00c1e257 has its CatchHandler @ 00b1e1a4 */
    fVar9 = *(float *)(this + 0x20) / (float)*(int *)(*(long *)(this + 0xa8) + 0x88);
    local_c8 = fVar12 * fVar9 * 2.5;
    fStack_c4 = (fVar9 / fVar12) * 1.5 * 2.5;
    Surface::BlitScaled(*(undefined4 *)(this + 0x1df8),*(float *)(this + 0x1f7c) - fVar9 * 128.0,0,
                        *(long *)(this + 0xa8) + 0x60,&local_c8,0,0xffffffff,0);
                    /* try { // try from 00b1e258 to 00c1e26b has its CatchHandler @ 00b1f06c */
    lVar1 = 0;
                    /* try { // try from 00b1e26c to 00c1e27b has its CatchHandler @ 00b1f074 */
    fVar9 = (*(float *)(this + 0x20) / (float)*(int *)(*(long *)(this + 0xa8) + 0x28)) * 0.5;
    do {
      if (*(int *)(this + lVar1 * 4 + 0xf8) == 0) {
        fVar10 = *(float *)(this + lVar1 * 4 + 0x1df8) +
                 *(float *)(this + 0x1de4) * (*(float *)(this + 0x1dec) - *param_3);
                    /* try { // try from 00b1e2ac to 00c1e2bf has its CatchHandler @ 00b1f12c */
        *(float *)(this + lVar1 * 4 + 0x1df8) = fVar10;
                    /* try { // try from 00b1e2c0 to 00c1e2d3 has its CatchHandler @ 00b1f134 */
        fVar11 = *(float *)(this + lVar1 * 4 + 0x1f7c) +
                 *(float *)(this + 0x1de4) * 0.1 * (*(float *)(this + 0x1df0) - param_3[1]);
                    /* try { // try from 00b1e2d4 to 00c1e2e3 has its CatchHandler @ 00b1f13c */
        *(float *)(this + lVar1 * 4 + 0x1f7c) = fVar11;
        local_d0 = fVar9 * *(float *)(this + lVar1 * 8 + 0x458);
        local_d8 = 0;
        fStack_cc = fVar9 * *(float *)(this + lVar1 * 8 + 0x45c);
                    /* try { // try from 00b1e304 to 00c1e317 has its CatchHandler @ 00b1f184 */
                    /* try { // try from 00b1e31c to 00c1e333 has its CatchHandler @ 00b1f0bc */
        SurfaceAnim::BlitScaledAnim
                  ((SurfaceAnim *)(fVar10 + *(float *)(this + 0x20) * 0.75),
                   fVar11 + *(float *)(this + 0x24) * 0.1,0,*(undefined8 *)(this + 0xb0),0,0,
                   &local_d0,0,0xffffffff,&local_d8,this[lVar1 + 0x3f8],0,0,0);
        break;
      }
      lVar1 = lVar1 + 1;
                    /* try { // try from 00b1e27c to 00c1e2ab has its CatchHandler @ 00b1e1a4 */
    } while (lVar1 < 0x60);
                    /* try { // try from 00b1e344 to 00c1e357 has its CatchHandler @ 00b1f18c */
    lVar1 = 0;
    lVar2 = 0;
    lVar5 = 0x458;
                    /* try { // try from 00b1e358 to 00c1e36f has its CatchHandler @ 00b1f0f4 */
    pBVar4 = this;
    do {
      lVar7 = 3;
      lVar3 = lVar1;
      pBVar6 = pBVar4;
      lVar8 = lVar5;
      do {
        if (0 < *(int *)(pBVar6 + 0xf8)) {
                    /* try { // try from 00b1e38c to 00c1e3c7 has its CatchHandler @ 00b1f064 */
          fVar11 = (float)(int)lVar3 * 0.01;
          fVar10 = *(float *)(pBVar6 + 0x1df8) +
                   (fVar11 + *(float *)(this + 0x1de4)) * (*(float *)(this + 0x1dec) - *param_3);
          *(float *)(pBVar6 + 0x1df8) = fVar10;
                    /* try { // try from 00b1e3c8 to 00c1e3d3 has its CatchHandler @ 00b1f21c */
          fVar11 = *(float *)(pBVar6 + 0x1f7c) +
                   (fVar11 + *(float *)(this + 0x1de4)) * 0.1 *
                   (*(float *)(this + 0x1df0) - param_3[1]);
          *(float *)(pBVar6 + 0x1f7c) = fVar11;
                    /* try { // try from 00b1e3d4 to 00c1e3e7 has its CatchHandler @ 00b1f224 */
          local_e8 = 0;
                    /* try { // try from 00b1e3e8 to 00c1e3fb has its CatchHandler @ 00b1f22c */
          local_e0 = fVar9 * *(float *)(this + lVar8);
          fStack_dc = fVar9 * *(float *)(this + lVar8 + 4);
                    /* try { // try from 00b1e3fc to 00c1e40f has its CatchHandler @ 00b1f234 */
                    /* try { // try from 00b1e410 to 00c1e423 has its CatchHandler @ 00b1f23c */
                    /* try { // try from 00b1e424 to 00c1e437 has its CatchHandler @ 00b1f244 */
          SurfaceAnim::BlitScaledAnim
                    ((SurfaceAnim *)(fVar10 + *(float *)(pBVar6 + 0x758)),
                     *(float *)(pBVar6 + 0x278) + fVar11,0,
                     *(long *)(this + 0xb0) + (long)*(int *)(pBVar6 + 0xf8) * 0x70,0,0,&local_e0,0,
                     0xffffffff,&local_e8,this[lVar3 + 0x3f8],0,0,0);
        }
                    /* try { // try from 00b1e438 to 00c1e44f has its CatchHandler @ 00b1f24c */
        pBVar6 = pBVar6 + 4;
        lVar3 = lVar3 + 1;
        lVar8 = lVar8 + 8;
        lVar7 = lVar7 + -1;
      } while (lVar7 != 0);
                    /* try { // try from 00b1e450 to 00c1e47b has its CatchHandler @ 00b1f254 */
      pBVar4 = pBVar4 + 0xc;
      lVar1 = lVar1 + 3;
      lVar5 = lVar5 + 0x18;
      lVar2 = lVar2 + 1;
    } while (lVar2 != 0x20);
                    /* try { // try from 00b1e47c to 00c1e533 has its CatchHandler @ 00b1e1a4 */
    lVar1 = ___stack_chk_guard;
    if (0 < (int)(*(float *)(this + 0x1c) * 255.0)) {
      GetScreenRect();
      DrawFilledRect(aCStack_f8,(int)(*(float *)(this + 0x1c) * 255.0) - 0x100);
      lVar1 = GetBaseApp();
      *(float *)(this + 0x1c) = *(float *)(this + 0x1c) + (float)*(int *)(lVar1 + 0x308) / -1000.0;
      lVar1 = ___stack_chk_guard;
    }
  }
  if (lVar1 == local_98) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
