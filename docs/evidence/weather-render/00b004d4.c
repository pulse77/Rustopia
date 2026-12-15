/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_City::Render(CL_Vec2<float>, float) */

void __thiscall Background_City::Render(float param_1,Background_City *this,float *param_3)

{
  float *pfVar1;
  long lVar2;
  int iVar3;
  long lVar4;
  undefined8 uVar5;
  BaseApp *this_00;
  float fVar6;
  float fVar7;
  float fVar8;
  float fVar9;
  float fVar10;
  CL_Rectf aCStack_c8 [16];
  undefined8 local_b8;
  float local_b0;
  float local_ac;
  float local_a8;
  float fStack_a4;
  float local_a0;
  float fStack_9c;
  long local_98;

  lVar2 = ___stack_chk_guard;
                    /* catch() { ... } // from try @ 00affd64 with catch @ 00b004e8 */
  local_98 = ___stack_chk_guard;
  local_a8 = *(float *)(this + 0x20) * 0.125;
  fStack_a4 = *(float *)(this + 0x24) * 0.015625;
  Surface::BlitScaled(0,0,0,this + 0x108,&local_a8,0,0xffffffff,0);
  if (0.1 < param_1) {
    lVar4 = GetWorldRenderer();
    uVar5 = ParticleSystem::GetImageSurface((ParticleSystem *)(lVar4 + 200));
    lVar4 = 0;
    iVar3 = 0;
                    /* try { // try from 00b005cc to 00c0062f has its CatchHandler @ 00b005cc
                       catch() { ... } // from try @ 00b005cc with catch @ 00b005cc
                       catch() { ... } // from try @ 00b006b0 with catch @ 00b005cc
                       catch() { ... } // from try @ 00b01a6c with catch @ 00b005cc */
    do {
      pfVar1 = (float *)(*(long *)(this + 0x178) + lVar4 * 0x10);
      local_b0 = pfVar1[2];
      local_ac = pfVar1[2];
                    /* try { // try from 00b00630 to 00c00643 has its CatchHandler @ 00b02970 */
      local_b8 = 0;
                    /* try { // try from 00b00644 to 00c00653 has its CatchHandler @ 00b02974 */
      SurfaceAnim::BlitRotatedAnim
                (*pfVar1 - *param_3 * pfVar1[3],pfVar1[1],0x41a00000,uVar5,1,3,&local_b0,1,
                 0xffffffff,&local_b8,0,0,0);
      fVar6 = *(float *)(*(long *)(this + 0x178) + lVar4 * 0x10 + 0xc);
      if ((iVar3 != 0) || (fVar6 <= 0.2)) {
                    /* try { // try from 00b006e4 to 00c006ef has its CatchHandler @ 00b0291c */
                    /* try { // try from 00b006f0 to 00c00703 has its CatchHandler @ 00b02d48 */
        if ((iVar3 != 1) || (fVar6 <= 0.4)) {
          if ((iVar3 == 2) && (0.6 < fVar6)) {
            fVar8 = *(float *)(this + 0x20);
            fVar7 = fVar8 * 0.001953125;
            fVar6 = (float)(int)(*param_3 * -0.4 * *(float *)(this + 0x28) -
                                fVar7 * *(float *)(this + 0x16c));
            do {
              fVar10 = fVar6;
              fVar6 = fVar7 * 512.0 + fVar10;
            } while (fVar6 < 0.0);
            if (fVar10 <= fVar8) {
              do {
                local_a0 = fVar7;
                fStack_9c = fVar7;
                Surface::BlitScaled(fVar10,fVar7 * -20.0,0,*(long *)(this + 0xa0) + 0x60,&local_a0,0
                                    ,0xffffffff,0);
                fVar10 = fVar7 * 512.0 + fVar10;
              } while (fVar10 <= fVar8);
            }
            iVar3 = 3;
          }
        }
        else {
          fVar8 = *(float *)(this + 0x20);
                    /* try { // try from 00b00708 to 00c00727 has its CatchHandler @ 00b029b8 */
          fVar7 = fVar8 * 0.001953125;
          fVar6 = (float)(int)(*param_3 * -0.2 * *(float *)(this + 0x28) -
                              fVar7 * *(float *)(this + 0x168));
          do {
            fVar10 = fVar6;
            fVar6 = fVar7 * 512.0 + fVar10;
          } while (fVar6 < 0.0);
                    /* try { // try from 00b00738 to 00c00767 has its CatchHandler @ 00b0291c */
          if (fVar10 <= fVar8) {
            do {
              local_a0 = fVar7;
              fStack_9c = fVar7;
                    /* try { // try from 00b00768 to 00c0076f has its CatchHandler @ 00b02d58 */
              Surface::BlitScaled(fVar10,fVar7 * -20.0,0,*(undefined8 *)(this + 0xa0),&local_a0,0,
                                  0xffffffff,0);
                    /* try { // try from 00b00770 to 00c0086f has its CatchHandler @ 00b0291c */
              fVar10 = fVar7 * 512.0 + fVar10;
            } while (fVar10 <= fVar8);
          }
          iVar3 = 2;
        }
      }
      else {
        fVar10 = *(float *)(this + 0x20);
        fVar7 = *(float *)(this + 0x24);
        fVar8 = fVar10 * 0.001953125;
                    /* try { // try from 00b00678 to 00c0068b has its CatchHandler @ 00b02cec */
        fVar6 = (float)(int)(*param_3 * -0.8 * *(float *)(this + 0x28));
        do {
          fVar9 = fVar6;
                    /* try { // try from 00b0068c to 00c0069f has its CatchHandler @ 00b02cf8 */
          fVar6 = fVar8 * 512.0 + fVar9;
        } while (fVar6 < 0.0);
        if (fVar9 <= fVar10) {
                    /* try { // try from 00b006a0 to 00c006af has its CatchHandler @ 00b02d00 */
          do {
            local_a0 = fVar8;
            fStack_9c = fVar8;
                    /* try { // try from 00b006b0 to 00c006e3 has its CatchHandler @ 00b005cc */
            Surface::BlitScaled(fVar9,fVar7 + 2.0,0,this + 0xa8,&local_a0,4,0xffffffff,0);
            fVar9 = fVar8 * 512.0 + fVar9;
          } while (fVar9 <= fVar10);
        }
        iVar3 = 1;
      }
      lVar4 = lVar4 + 1;
    } while (lVar4 != 200);
    fVar7 = *(float *)(this + 0x20);
    fVar8 = fVar7 * 0.001953125;
    fVar6 = (float)(int)(*param_3 * -0.6 * *(float *)(this + 0x28) -
                        fVar8 * *(float *)(this + 0x170));
    do {
      fVar10 = fVar6;
      fVar6 = fVar8 * 512.0 + fVar10;
                    /* try { // try from 00b00870 to 00c00883 has its CatchHandler @ 00b02d68 */
    } while (fVar6 < 0.0);
    if (fVar10 <= fVar7) {
                    /* try { // try from 00b00884 to 00c00897 has its CatchHandler @ 00b02d6c */
      do {
                    /* try { // try from 00b00898 to 00c008ab has its CatchHandler @ 00b02d74 */
        local_a0 = fVar8;
        fStack_9c = fVar8;
                    /* try { // try from 00b008b0 to 00c008bb has its CatchHandler @ 00b02d7c */
        Surface::BlitScaled(fVar10,fVar8 * -20.0,0,*(long *)(this + 0xa0) + 0xc0,&local_a0,0,
                            0xffffffff,0);
        fVar10 = fVar8 * 512.0 + fVar10;
                    /* try { // try from 00b008bc to 00c008cf has its CatchHandler @ 00b02d84 */
      } while (fVar10 <= fVar7);
    }
                    /* try { // try from 00b008d0 to 00c008db has its CatchHandler @ 00b02d8c */
    if (0 < (int)(*(float *)(this + 0x1c) * 255.0)) {
      GetScreenRect();
      DrawFilledRect(aCStack_c8,(int)(*(float *)(this + 0x1c) * 255.0) - 0x100);
      this_00 = (BaseApp *)GetBaseApp();
      iVar3 = BaseApp::GetDeltaTick(this_00);
                    /* try { // try from 00b0090c to 00c0091f has its CatchHandler @ 00b02de4 */
                    /* try { // try from 00b00920 to 00c00933 has its CatchHandler @ 00b02de8 */
      *(float *)(this + 0x1c) =
           *(float *)(this + 0x1c) - (float)iVar3 / (C_ONE_THOUSAND + DAT_015f908c * -0.5);
    }
  }
                    /* try { // try from 00b00934 to 00c00947 has its CatchHandler @ 00b02df0 */
  if (lVar2 == local_98) {
                    /* try { // try from 00b0094c to 00c0097b has its CatchHandler @ 00b02abc */
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
