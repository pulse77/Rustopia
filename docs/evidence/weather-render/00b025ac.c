/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Mars::Render(CL_Vec2<float>, float) */

void __thiscall Background_Mars::Render(float param_1,Background_Mars *this,float *param_3)

{
  long lVar1;
  int iVar2;
  int iVar3;
  long lVar4;
  long lVar5;
  float fVar6;
  float fVar7;
  float fVar8;
  float fVar9;
  float fVar10;
  float fVar11;
  float fVar12;
  CL_Rectf aCStack_e8 [16];
  undefined8 local_d8;
  float local_d0;
  float fStack_cc;
  undefined8 local_c8;
  float local_c0;
  float fStack_bc;
  undefined8 local_b8;
  undefined4 local_b0;
  undefined4 local_ac;
  float local_a8;
  float fStack_a4;
  CL_Rectf aCStack_a0 [16];
  float local_90;
  float fStack_8c;
  long local_88;

  lVar4 = ___stack_chk_guard;
  local_88 = ___stack_chk_guard;
  fVar7 = *(float *)(this + 0x20);
  fVar9 = *(float *)(this + 0x24);
  GetScreenRect();
  DrawFilledRect(aCStack_a0,0x37c6ff);
  local_a8 = fVar7 * 0.03125;
  fStack_a4 = fVar9 / 38.0;
  Surface::BlitScaled(0,(fVar9 / 38.0) * -1.5,0,this + 0x188,&local_a8,0,0xffffffff,0);
  if (0.1 < param_1) {
    lVar5 = -0x15e0;
    do {
      lVar1 = *(long *)(this + 0x1e8) + lVar5;
      local_b0 = *(undefined4 *)(lVar1 + 0x15f0);
      iVar3 = *(int *)(lVar1 + 0x15e0);
      local_ac = *(undefined4 *)(lVar1 + 0x15f0);
      iVar2 = iVar3 + 3;
      if (-1 < iVar3) {
        iVar2 = iVar3;
      }
      local_b8 = 0;
      SurfaceAnim::BlitRotatedAnim
                (*(undefined4 *)(lVar1 + 0x15e4),*(undefined4 *)(lVar1 + 0x15e8),
                 *(undefined4 *)(lVar1 + 0x15ec),this + 0x110,iVar3 % 4,iVar2 >> 2,&local_b0,1,
                 *(undefined4 *)(lVar1 + 0x15f8),&local_b8,0,0,0);
      lVar5 = lVar5 + 0x1c;
    } while (lVar5 != 0);
    local_c0 = (*(float *)(this + 0x20) / 161.0) / 10.0;
    local_c8 = 0;
    fStack_bc = local_c0;
    SurfaceAnim::BlitScaledAnim
              ((SurfaceAnim *)(*(float *)(this + 0x20) * 0.1),*(float *)(this + 0x24) * 0.1,0,
               this + 0xa0,0,0,&local_c0,0,0xa0c8ffff,&local_c8,0,0,0,0);
    local_d0 = (*(float *)(this + 0x20) / 161.0) / 15.0;
    local_d8 = 0;
    fStack_cc = local_d0;
    SurfaceAnim::BlitScaledAnim
              ((SurfaceAnim *)(*(float *)(this + 0x20) * 0.6),*(float *)(this + 0x24) * 0.3,0,
               this + 0xa0,0,0,&local_d0,0,0x8080ffc8,&local_d8,0,0,0,0);
    fVar6 = *param_3;
    fVar11 = *(float *)(this + 0x20);
    fVar9 = *(float *)(this + 0x24);
    fVar8 = *(float *)(this + 0x28);
    fVar12 = fVar11 * 0.001953125;
    fVar7 = (float)(int)(fVar6 * -0.2 * fVar8);
    do {
      fVar10 = fVar7;
      fVar7 = fVar12 * 512.0 + fVar10;
    } while (fVar7 < 0.0);
    if (fVar10 <= fVar11) {
      do {
        local_90 = fVar12;
        fStack_8c = fVar12;
        Surface::BlitScaled(fVar10,fVar9 + 2.0 + fVar12 * -46.0,0,*(undefined8 *)(this + 0x180),
                            &local_90,4,0xff,0);
        fVar10 = fVar12 * 512.0 + fVar10;
      } while (fVar10 <= fVar11);
      fVar6 = *param_3;
      fVar11 = *(float *)(this + 0x20);
      fVar9 = *(float *)(this + 0x24);
      fVar8 = *(float *)(this + 0x28);
    }
    fVar12 = fVar11 * 0.001953125;
    fVar7 = (float)(int)(fVar6 * -0.4 * fVar8);
    do {
      fVar10 = fVar7;
      fVar7 = fVar12 * 512.0 + fVar10;
    } while (fVar7 < 0.0);
    if (fVar10 <= fVar11) {
      do {
        local_90 = fVar12;
        fStack_8c = fVar12;
        Surface::BlitScaled(fVar10,fVar9 + 2.0 + fVar12 * 60.0,0,*(long *)(this + 0x180) + 0x60,
                            &local_90,4,0xff,0);
        fVar10 = fVar12 * 512.0 + fVar10;
      } while (fVar10 <= fVar11);
      fVar6 = *param_3;
      fVar11 = *(float *)(this + 0x20);
      fVar9 = *(float *)(this + 0x24);
      fVar8 = *(float *)(this + 0x28);
    }
    fVar12 = fVar11 * 0.001953125;
    fVar7 = (float)(int)(fVar6 * -0.6 * fVar8);
    do {
      fVar6 = fVar7;
      fVar7 = fVar12 * 512.0 + fVar6;
    } while (fVar7 < 0.0);
    if (fVar6 <= fVar11) {
                    /* catch() { ... } // from try @ 00b006e4 with catch @ 00b0291c
                       catch() { ... } // from try @ 00b00738 with catch @ 00b0291c
                       catch() { ... } // from try @ 00b00770 with catch @ 00b0291c
                       catch() { ... } // from try @ 00b00b54 with catch @ 00b0291c
                       catch() { ... } // from try @ 00b00c84 with catch @ 00b0291c
                       catch() { ... } // from try @ 00b00d08 with catch @ 00b0291c
                       catch() { ... } // from try @ 00b00f5c with catch @ 00b0291c
                       catch() { ... } // from try @ 00b00fcc with catch @ 00b0291c
                       catch() { ... } // from try @ 00b010d4 with catch @ 00b0291c
                       catch() { ... } // from try @ 00b01118 with catch @ 00b0291c
                       catch() { ... } // from try @ 00b013c4 with catch @ 00b0291c
                       catch() { ... } // from try @ 00b0142c with catch @ 00b0291c
                       catch() { ... } // from try @ 00b01564 with catch @ 00b0291c
                       catch() { ... } // from try @ 00b01658 with catch @ 00b0291c
                       catch() { ... } // from try @ 00b01890 with catch @ 00b0291c
                       catch() { ... } // from try @ 00b018f8 with catch @ 00b0291c
                       catch() { ... } // from try @ 00b01a34 with catch @ 00b0291c */
      do {
        local_90 = fVar12;
        fStack_8c = fVar12;
        Surface::BlitScaled(fVar6,fVar9 + 2.0,0,*(long *)(this + 0x180) + 0xc0,&local_90,4,0xff,0);
        fVar6 = fVar12 * 512.0 + fVar6;
      } while (fVar6 <= fVar11);
    }
                    /* catch() { ... } // from try @ 00b00b98 with catch @ 00b02968 */
                    /* catch() { ... } // from try @ 00b00630 with catch @ 00b02970 */
                    /* catch() { ... } // from try @ 00b00644 with catch @ 00b02974 */
    if (0 < (int)(*(float *)(this + 0x1c) * 255.0)) {
      GetScreenRect();
      DrawFilledRect(aCStack_e8,(int)(*(float *)(this + 0x1c) * 255.0) - 0x100);
      lVar5 = GetBaseApp();
                    /* catch() { ... } // from try @ 00b00708 with catch @ 00b029b8 */
      *(float *)(this + 0x1c) = *(float *)(this + 0x1c) + (float)*(int *)(lVar5 + 0x308) / -1000.0;
    }
  }
  if (lVar4 == local_88) {
                    /* catch() { ... } // from try @ 00b009b4 with catch @ 00b029d4 */
                    /* catch() { ... } // from try @ 00b00aa0 with catch @ 00b029dc */
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
