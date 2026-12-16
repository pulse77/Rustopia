
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Pagoda::Render(CL_Vec2<float>, float) */

void __thiscall Background_Pagoda::Render(float param_1,Background_Pagoda *this,float *param_3)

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
  CL_Rectf aCStack_f0 [16];
  float local_e0;
  float local_dc;
  undefined8 local_d8;
  float local_d0;
  float fStack_cc;
  undefined8 local_c8;
  undefined4 local_c0;
  undefined4 local_bc;
  undefined8 local_b8;
  float local_b0;
  float fStack_ac;
  float local_a8;
  float fStack_a4;
  CL_Rectf aCStack_a0 [16];
  float local_90;
  float fStack_8c;
  long local_88;
  
  lVar4 = ___stack_chk_guard;
  local_88 = ___stack_chk_guard;
  fVar6 = *(float *)(this + 0x20);
  fVar8 = *(float *)(this + 0x24);
  GetScreenRect();
  DrawFilledRect(aCStack_a0,0x443c0fff);
  local_a8 = fVar6 * 0.5;
  fStack_a4 = fVar8 / 40.0;
  Surface::BlitScaled(0,0,0,this + 0x188,&local_a8,0,0xffffffff,0);
  if (param_1 <= 0.1) {
    local_b0 = (*(float *)(this + 0x20) / 161.0) / 6.0;
    local_b8 = 0;
    fStack_ac = local_b0;
    SurfaceAnim::BlitScaledAnim
              ((SurfaceAnim *)(*(float *)(this + 0x20) * 0.1),*(float *)(this + 0x24) * 0.1,0,
               this + 0xa0,0,0,&local_b0,0,0xffffffff,&local_b8,0,0,0,0);
  }
  else {
    lVar5 = -0x15e0;
    do {
      lVar1 = *(long *)(this + 0x1e8) + lVar5;
      iVar3 = *(int *)(lVar1 + 0x15e0);
      if (iVar3 - 1U < 7) {
        local_c0 = *(undefined4 *)(lVar1 + 0x15f0);
        local_bc = *(undefined4 *)(lVar1 + 0x15f0);
        iVar2 = iVar3 + 3;
        if (-1 < iVar3) {
          iVar2 = iVar3;
        }
        local_c8 = 0;
        SurfaceAnim::BlitRotatedAnim
                  (*(undefined4 *)(lVar1 + 0x15e4),*(undefined4 *)(lVar1 + 0x15e8),
                   *(undefined4 *)(lVar1 + 0x15ec),this + 0x110,iVar3 % 4,iVar2 >> 2,&local_c0,1,
                   *(undefined4 *)(lVar1 + 0x15f8),&local_c8,0,0,0);
      }
      lVar5 = lVar5 + 0x1c;
    } while (lVar5 != 0);
    local_d0 = (*(float *)(this + 0x20) / 161.0) / 6.0;
    local_d8 = 0;
    fStack_cc = local_d0;
    SurfaceAnim::BlitScaledAnim
              ((SurfaceAnim *)(*(float *)(this + 0x20) * 0.1),*(float *)(this + 0x24) * 0.1,0,
               this + 0xa0,0,0,&local_d0,0,0xffffffff,&local_d8,0,0,0,0);
    local_e0 = *param_3;
    local_dc = param_3[1];
    DrawHill(this,0,&local_e0);
    fVar7 = *param_3;
    fVar11 = *(float *)(this + 0x20);
    fVar8 = *(float *)(this + 0x24);
    fVar9 = *(float *)(this + 0x28);
    fVar12 = fVar11 * 0.001953125;
    fVar6 = (float)(int)(fVar7 * -0.4 * fVar9);
    do {
      fVar10 = fVar6;
      fVar6 = fVar12 * 512.0 + fVar10;
    } while (fVar6 < 0.0);
    if (fVar10 <= fVar11) {
      do {
        local_90 = fVar12;
        fStack_8c = fVar12;
        Surface::BlitScaled(fVar10,fVar8 + 2.0 + fVar12 * -0.0,0,*(long *)(this + 0x180) + 0x60,
                            &local_90,4,0xffffffff,0);
        fVar10 = fVar12 * 512.0 + fVar10;
      } while (fVar10 <= fVar11);
      fVar7 = *param_3;
      fVar11 = *(float *)(this + 0x20);
      fVar8 = *(float *)(this + 0x24);
      fVar9 = *(float *)(this + 0x28);
    }
    fVar12 = fVar11 * 0.001953125;
    fVar6 = (float)(int)(fVar7 * -0.8 * fVar9);
    do {
      fVar7 = fVar6;
      fVar6 = fVar12 * 512.0 + fVar7;
    } while (fVar6 < 0.0);
    if (fVar7 <= fVar11) {
      do {
        local_90 = fVar12;
        fStack_8c = fVar12;
        Surface::BlitScaled(fVar7,fVar8 + 2.0,0,*(long *)(this + 0x180) + 0xc0,&local_90,4,
                            0xffffffff,0);
        fVar7 = fVar12 * 512.0 + fVar7;
      } while (fVar7 <= fVar11);
    }
    if (0 < (int)(*(float *)(this + 0x1c) * 255.0)) {
      GetScreenRect();
      DrawFilledRect(aCStack_f0,(int)(*(float *)(this + 0x1c) * 255.0) - 0x100);
      lVar5 = GetBaseApp();
      *(float *)(this + 0x1c) = *(float *)(this + 0x1c) + (float)*(int *)(lVar5 + 0x308) / -1000.0;
    }
  }
  if (lVar4 == local_88) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}

