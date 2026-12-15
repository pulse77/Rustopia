/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Bountiful::Render(CL_Vec2<float>, float) */

void __thiscall
Background_Bountiful::Render(undefined8 param_1,Background_Bountiful *this,float *param_3)

{
  undefined4 uVar1;
  undefined4 uVar2;
  long lVar3;
  long lVar4;
  float fVar5;
  float fVar6;
  float fVar7;
  float fVar8;
  float fVar9;
  CL_Rectf aCStack_e0 [16];
  float local_d0;
  float local_cc;
  float local_c8;
  float local_c4;
  float local_c0;
  float local_bc;
  float local_b8;
  float local_b4;
  undefined8 local_b0;
  float local_a8;
  float fStack_a4;
  CL_Rectf aCStack_a0 [16];
  float local_90;
  float fStack_8c;
  long local_88;

  lVar3 = ___stack_chk_guard;
  local_88 = ___stack_chk_guard;
  GetScreenRect();
  DrawFilledRect(aCStack_a0,0xefae00ff);
  if (0.1 < (float)param_1) {
    local_a8 = (*(float *)(this + 0x20) / 161.0) / 6.0;
    local_b0 = 0;
    fStack_a4 = local_a8;
    SurfaceAnim::BlitScaledAnim
              ((SurfaceAnim *)(*(float *)(this + 0x20) * 0.7),*(float *)(this + 0x24) * 0.1,0,
               this + 0xa8,0,0,&local_a8,0,0xffffffff,&local_b0,0,0,0,0);
    Background_Clouds::SortClouds(*(Background_Clouds **)(this + 0xa0));
    local_b8 = *param_3;
    local_b4 = param_3[1];
    (**(code **)(**(long **)(this + 0xa0) + 0x10))
              (param_1,0,0x3e4ccccd,*(long **)(this + 0xa0),&local_b8);
    local_c0 = *param_3;
    fVar8 = *(float *)(this + 0x20);
    fVar5 = *(float *)(this + 0x24);
    fVar9 = fVar8 * 0.001953125;
    uVar2 = 0x28ff00ff;
    fVar6 = (float)(int)-(local_c0 * 0.2 * *(float *)(this + 0x28));
    do {
      fVar7 = fVar6;
      fVar6 = fVar9 * 512.0 + fVar7;
    } while (fVar6 < 0.0);
    uVar1 = uVar2;
    if (this[0x9c] == (Background_Bountiful)0x0) {
      uVar1 = 0xffffffff;
    }
    if (fVar7 <= fVar8) {
      do {
        local_90 = fVar9;
        fStack_8c = fVar9;
        Surface::BlitScaled(fVar7,fVar5 + 2.0 + fVar9 * -46.0,0,*(undefined8 *)(this + 0x118),
                            &local_90,4,uVar1,0);
        fVar7 = fVar9 * 512.0 + fVar7;
      } while (fVar7 <= fVar8);
      local_c0 = *param_3;
    }
    local_bc = param_3[1];
    (**(code **)(**(long **)(this + 0xa0) + 0x10))
              (param_1,0x3e4ccccd,0x3ecccccd,*(long **)(this + 0xa0),&local_c0);
    local_c8 = *param_3;
    fVar8 = *(float *)(this + 0x20);
    fVar5 = *(float *)(this + 0x24);
    fVar9 = fVar8 * 0.001953125;
    fVar6 = (float)(int)-(local_c8 * 0.4 * *(float *)(this + 0x28));
    do {
      fVar7 = fVar6;
      fVar6 = fVar9 * 512.0 + fVar7;
    } while (fVar6 < 0.0);
    uVar1 = uVar2;
    if (this[0x9c] == (Background_Bountiful)0x0) {
      uVar1 = 0xffffffff;
    }
    if (fVar7 <= fVar8) {
      do {
        local_90 = fVar9;
        fStack_8c = fVar9;
        Surface::BlitScaled(fVar7,fVar5 + 2.0 + fVar9 * 60.0,0,*(long *)(this + 0x118) + 0x60,
                            &local_90,4,uVar1,0);
        fVar7 = fVar9 * 512.0 + fVar7;
      } while (fVar7 <= fVar8);
      local_c8 = *param_3;
    }
    local_c4 = param_3[1];
    (**(code **)(**(long **)(this + 0xa0) + 0x10))
              (param_1,0x3ecccccd,0x3f19999a,*(long **)(this + 0xa0),&local_c8);
    local_d0 = *param_3;
    fVar8 = *(float *)(this + 0x20);
    fVar5 = *(float *)(this + 0x24);
    fVar9 = fVar8 * 0.001953125;
    fVar6 = (float)(int)-(local_d0 * 0.6 * *(float *)(this + 0x28));
    do {
      fVar7 = fVar6;
      fVar6 = fVar9 * 512.0 + fVar7;
    } while (fVar6 < 0.0);
    if (this[0x9c] == (Background_Bountiful)0x0) {
      uVar2 = 0xffffffff;
    }
    if (fVar7 <= fVar8) {
      do {
        local_90 = fVar9;
        fStack_8c = fVar9;
        Surface::BlitScaled(fVar7,fVar5 + 2.0,0,*(long *)(this + 0x118) + 0xc0,&local_90,4,uVar2,0);
        fVar7 = fVar9 * 512.0 + fVar7;
      } while (fVar7 <= fVar8);
      local_d0 = *param_3;
    }
    local_cc = param_3[1];
    (**(code **)(**(long **)(this + 0xa0) + 0x10))
              (param_1,0x3f19999a,0x3f800000,*(long **)(this + 0xa0),&local_d0);
    if (0 < (int)(*(float *)(this + 0x1c) * 255.0)) {
      GetScreenRect();
      DrawFilledRect(aCStack_e0,(int)(*(float *)(this + 0x1c) * 255.0) - 0x100);
      lVar4 = GetBaseApp();
      *(float *)(this + 0x1c) = *(float *)(this + 0x1c) + (float)*(int *)(lVar4 + 0x308) / -1000.0;
    }
  }
  if (lVar3 == local_88) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
