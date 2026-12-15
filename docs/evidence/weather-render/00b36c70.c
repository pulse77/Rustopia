/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Wolf::Render(CL_Vec2<float>, float) */

void __thiscall Background_Wolf::Render(float param_1,Background_Wolf *this,float *param_3)

{
  int iVar1;
  int iVar2;
  long lVar3;
  bool bVar4;
  float *pfVar5;
  long lVar6;
  ulong uVar7;
  ulong uVar8;
  long lVar9;
  float fVar10;
  float fVar11;
  float fVar12;
  float fVar13;
  float fVar14;
  float fVar15;
  float fVar16;
  float fVar17;
  float fVar18;
  CL_Rectf aCStack_108 [16];
  undefined4 local_f8;
  undefined4 uStack_f4;
  float local_f0;
  float fStack_ec;
  undefined8 local_e8;
  float local_e0;
  float fStack_dc;
  undefined8 local_d8;
  undefined4 local_d0;
  undefined4 local_cc;
  undefined8 local_c8;
  float local_c0;
  float fStack_bc;
  float local_b8;
  float fStack_b4;
  CL_Rectf aCStack_b0 [16];
  float local_a0;
  float fStack_9c;
  long local_98;

  lVar3 = ___stack_chk_guard;
                    /* try { // try from 00b36c84 to 00c36dbf has its CatchHandler @ 00b35d30 */
                    /* catch() { ... } // from try @ 00b36c54 with catch @ 00b36c88 */
                    /* catch() { ... } // from try @ 00b363ec with catch @ 00b36c8c */
  local_98 = ___stack_chk_guard;
  fVar15 = *(float *)(this + 0x20);
  fVar17 = *(float *)(this + 0x24);
  GetScreenRect();
                    /* catch() { ... } // from try @ 00b36398 with catch @ 00b36cdc */
                    /* catch() { ... } // from try @ 00b36360 with catch @ 00b36ce0 */
  DrawFilledRect(aCStack_b0,0x122c8ff);
  local_b8 = fVar15 * 0.125;
  fStack_b4 = fVar17 * 0.015625;
  Surface::BlitScaled(0,0,0,this + 0x210,&local_b8,0,0xffffffff,0);
  if (param_1 <= 0.1) {
                    /* catch() { ... } // from try @ 00b36eb0 with catch @ 00b37108 */
    local_c0 = (*(float *)(this + 0x20) / 161.0) / 6.0;
    local_c8 = 0;
    fStack_bc = local_c0;
    SurfaceAnim::BlitScaledAnim
              ((SurfaceAnim *)(*(float *)(this + 0x20) * 0.1),*(float *)(this + 0x24) * 0.1,0,
               this + 0xb8,0,0,&local_c0,0,0xffffffff,&local_c8,0,0,0,0);
  }
  else {
    lVar9 = -0x15e0;
    do {
      lVar6 = *(long *)(this + 0x270) + lVar9;
      iVar2 = *(int *)(lVar6 + 0x15e0);
      if (iVar2 - 1U < 7) {
        local_d0 = *(undefined4 *)(lVar6 + 0x15f0);
        local_cc = *(undefined4 *)(lVar6 + 0x15f0);
        iVar1 = iVar2 + 3;
        if (-1 < iVar2) {
          iVar1 = iVar2;
        }
        local_d8 = 0;
        SurfaceAnim::BlitRotatedAnim
                  (*(undefined4 *)(lVar6 + 0x15e4),*(undefined4 *)(lVar6 + 0x15e8),
                   *(undefined4 *)(lVar6 + 0x15ec),this + 0x128,iVar2 % 4,iVar1 >> 2,&local_d0,1,
                   *(undefined4 *)(lVar6 + 0x15f8),&local_d8,0,0,0);
      }
      lVar9 = lVar9 + 0x1c;
    } while (lVar9 != 0);
                    /* catch() { ... } // from try @ 00b36c1c with catch @ 00b36dbc */
                    /* try { // try from 00b36dc0 to 00c36dff has its CatchHandler @ 00b36dc0
                       catch() { ... } // from try @ 00b36dc0 with catch @ 00b36dc0
                       catch() { ... } // from try @ 00b36e30 with catch @ 00b36dc0
                       catch() { ... } // from try @ 00b36ec4 with catch @ 00b36dc0 */
    local_e0 = (*(float *)(this + 0x20) / 161.0) * 0.25;
    local_e8 = 0;
    fStack_dc = local_e0;
                    /* try { // try from 00b36e00 to 00c36e0b has its CatchHandler @ 00b37078 */
    SurfaceAnim::BlitScaledAnim
              ((SurfaceAnim *)(*(float *)(this + 0x20) * 0.5),*(float *)(this + 0x24) * 0.1,0,
               this + 0xb8,0,0,&local_e0,1,0xffffffff,&local_e8,0,0,0,0);
                    /* try { // try from 00b36e0c to 00c36e17 has its CatchHandler @ 00b37088 */
    fVar11 = *param_3;
                    /* try { // try from 00b36e18 to 00c36e2f has its CatchHandler @ 00b37098 */
    fVar18 = *(float *)(this + 0x20);
    fVar10 = *(float *)(this + 0x24);
    fVar12 = *(float *)(this + 0x28);
                    /* try { // try from 00b36e30 to 00c36e97 has its CatchHandler @ 00b36dc0 */
    fVar16 = fVar18 * 0.001953125;
    fVar13 = (float)(int)(fVar11 * -0.2 * fVar12);
    do {
      fVar14 = fVar13;
      fVar13 = fVar16 * 512.0 + fVar14;
    } while (fVar13 < 0.0);
    if (fVar14 <= fVar18) {
      do {
        local_a0 = fVar16;
        fStack_9c = fVar16;
                    /* try { // try from 00b36e98 to 00c36ea3 has its CatchHandler @ 00b37080 */
        Surface::BlitScaled(fVar14,fVar10 + 2.0 + fVar16 * -46.0,0,*(undefined8 *)(this + 0x208),
                            &local_a0,4,0xff,0);
        fVar14 = fVar16 * 512.0 + fVar14;
                    /* try { // try from 00b36ea4 to 00c36eaf has its CatchHandler @ 00b37090 */
      } while (fVar14 <= fVar18);
      fVar11 = *param_3;
      fVar18 = *(float *)(this + 0x20);
      fVar10 = *(float *)(this + 0x24);
                    /* try { // try from 00b36eb0 to 00c36ec3 has its CatchHandler @ 00b37108 */
      fVar12 = *(float *)(this + 0x28);
    }
    fVar16 = fVar18 * 0.001953125;
                    /* try { // try from 00b36ec4 to 00c372ab has its CatchHandler @ 00b36dc0 */
    fVar13 = (float)(int)(fVar11 * -0.4 * fVar12);
    do {
      fVar14 = fVar13;
      fVar13 = fVar16 * 512.0 + fVar14;
    } while (fVar13 < 0.0);
    if (fVar14 <= fVar18) {
      do {
        local_a0 = fVar16;
        fStack_9c = fVar16;
        Surface::BlitScaled(fVar14,fVar10 + 2.0 + fVar16 * 60.0,0,*(long *)(this + 0x208) + 0x60,
                            &local_a0,4,0xff,0);
        fVar14 = fVar16 * 512.0 + fVar14;
      } while (fVar14 <= fVar18);
      fVar11 = *param_3;
      fVar18 = *(float *)(this + 0x20);
      fVar10 = *(float *)(this + 0x24);
      fVar12 = *(float *)(this + 0x28);
    }
    fVar16 = fVar18 * 0.001953125;
    fVar13 = (float)(int)(fVar11 * -0.6 * fVar12);
    do {
      fVar11 = fVar13;
      fVar13 = fVar16 * 512.0 + fVar11;
    } while (fVar13 < 0.0);
    if (fVar11 <= fVar18) {
      do {
        local_a0 = fVar16;
        fStack_9c = fVar16;
        Surface::BlitScaled(fVar11,fVar10 + 2.0,0,*(long *)(this + 0x208) + 0xc0,&local_a0,4,0xff,0)
        ;
        fVar11 = fVar16 * 512.0 + fVar11;
      } while (fVar11 <= fVar18);
    }
    lVar9 = *(long *)(this + 0xa0);
    lVar6 = *(long *)(this + 0xa8);
    if (lVar6 != lVar9) {
      fVar15 = fVar15 * 0.0009765625;
      uVar7 = 0;
      uVar8 = 1;
      do {
        if (0.0 < *(float *)(lVar9 + uVar7 * 0x18 + 8)) {
          pfVar5 = (float *)(lVar9 + uVar7 * 0x18);
          local_f0 = fVar15 * pfVar5[3];
          local_f8 = 0;
          uStack_f4 = 0;
          fStack_ec = local_f0;
          SurfaceAnim::BlitScaledAnim
                    ((SurfaceAnim *)(fVar15 * *pfVar5),fVar17 * 0.0009765625 * pfVar5[1],0,
                     this + 0x198,0,0,&local_f0,1,(int)(pfVar5[2] * 255.0) + -0x100,&local_f8,
                     *(undefined1 *)(pfVar5 + 5),0,0,0);
                    /* catch() { ... } // from try @ 00b36e00 with catch @ 00b37078 */
          lVar9 = *(long *)(this + 0xa0);
          lVar6 = *(long *)(this + 0xa8);
        }
                    /* catch() { ... } // from try @ 00b36e98 with catch @ 00b37080 */
                    /* catch() { ... } // from try @ 00b36e0c with catch @ 00b37088 */
                    /* catch() { ... } // from try @ 00b36ea4 with catch @ 00b37090 */
        bVar4 = uVar8 < (ulong)((lVar6 - lVar9 >> 3) * -0x5555555555555555);
        uVar7 = uVar8;
        uVar8 = (ulong)((int)uVar8 + 1);
      } while (bVar4);
    }
                    /* catch() { ... } // from try @ 00b36e18 with catch @ 00b37098 */
    if (0 < (int)(*(float *)(this + 0x1c) * 255.0)) {
      GetScreenRect();
      DrawFilledRect(aCStack_108,(int)(*(float *)(this + 0x1c) * 255.0) - 0x100);
      lVar9 = GetBaseApp();
      *(float *)(this + 0x1c) = *(float *)(this + 0x1c) + (float)*(int *)(lVar9 + 0x308) / -1000.0;
    }
  }
  if (lVar3 == local_98) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
