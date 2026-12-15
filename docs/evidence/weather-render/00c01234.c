/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Monochrome::Render(CL_Vec2<float>, float) */

void __thiscall
Background_Monochrome::Render(undefined8 param_1,Background_Monochrome *this,float *param_3)

{
  long lVar1;
  long lVar2;
  float fVar3;
  float fVar4;
  float fVar5;
  float fVar6;
  float fVar7;
  CL_Rectf aCStack_d0 [16];
  float local_c0;
  float local_bc;
  float local_b8;
  float local_b4;
  float local_b0;
  float local_ac;
  float local_a8;
  float local_a4;
  undefined8 local_a0;
  float local_98;
  float fStack_94;
  CL_Rectf aCStack_90 [16];
  float local_80;
  float fStack_7c;
  long local_78;

  lVar1 = ___stack_chk_guard;
  local_78 = ___stack_chk_guard;
  GetScreenRect();
  DrawFilledRect(aCStack_90,0xdcdcdcff);
  if (0.1 < (float)param_1) {
    local_98 = (*(float *)(this + 0x20) / 161.0) / 6.0;
    local_a0 = 0;
    fStack_94 = local_98;
    SurfaceAnim::BlitScaledAnim
              ((SurfaceAnim *)(*(float *)(this + 0x20) * 0.7),*(float *)(this + 0x24) * 0.1,0,
               this + 0xa8,0,0,&local_98,0,0xffffffff,&local_a0,0,0,0,0);
    Background_Clouds::SortClouds(*(Background_Clouds **)(this + 0xa0));
    local_a8 = *param_3;
    local_a4 = param_3[1];
    (**(code **)(**(long **)(this + 0xa0) + 0x10))
              (param_1,0,0x3e4ccccd,*(long **)(this + 0xa0),&local_a8);
    local_b0 = *param_3;
    fVar6 = *(float *)(this + 0x20);
    fVar3 = *(float *)(this + 0x24);
    fVar7 = fVar6 * 0.001953125;
    fVar4 = (float)(int)-(local_b0 * 0.2 * *(float *)(this + 0x28));
    do {
      fVar5 = fVar4;
      fVar4 = fVar7 * 512.0 + fVar5;
    } while (fVar4 < 0.0);
    if (fVar5 <= fVar6) {
      do {
        local_80 = fVar7;
        fStack_7c = fVar7;
        Surface::BlitScaled(fVar5,fVar3 + 2.0 + fVar7 * -46.0,0,*(undefined8 *)(this + 0x118),
                            &local_80,4,0xffffffff,0);
        fVar5 = fVar7 * 512.0 + fVar5;
      } while (fVar5 <= fVar6);
      local_b0 = *param_3;
    }
    local_ac = param_3[1];
    (**(code **)(**(long **)(this + 0xa0) + 0x10))
              (param_1,0x3e4ccccd,0x3ecccccd,*(long **)(this + 0xa0),&local_b0);
    local_b8 = *param_3;
    fVar6 = *(float *)(this + 0x20);
    fVar3 = *(float *)(this + 0x24);
    fVar7 = fVar6 * 0.001953125;
    fVar4 = (float)(int)-(local_b8 * 0.4 * *(float *)(this + 0x28));
    do {
      fVar5 = fVar4;
      fVar4 = fVar7 * 512.0 + fVar5;
    } while (fVar4 < 0.0);
    if (fVar5 <= fVar6) {
      do {
        local_80 = fVar7;
        fStack_7c = fVar7;
        Surface::BlitScaled(fVar5,fVar3 + 2.0 + fVar7 * 60.0,0,*(long *)(this + 0x118) + 0x60,
                            &local_80,4,0xffffffff,0);
        fVar5 = fVar7 * 512.0 + fVar5;
      } while (fVar5 <= fVar6);
      local_b8 = *param_3;
    }
    local_b4 = param_3[1];
    (**(code **)(**(long **)(this + 0xa0) + 0x10))
              (param_1,0x3ecccccd,0x3f19999a,*(long **)(this + 0xa0),&local_b8);
    local_c0 = *param_3;
    fVar6 = *(float *)(this + 0x20);
    fVar3 = *(float *)(this + 0x24);
    fVar7 = fVar6 * 0.001953125;
    fVar4 = (float)(int)-(local_c0 * 0.6 * *(float *)(this + 0x28));
    do {
      fVar5 = fVar4;
      fVar4 = fVar7 * 512.0 + fVar5;
    } while (fVar4 < 0.0);
    if (fVar5 <= fVar6) {
      do {
        local_80 = fVar7;
        fStack_7c = fVar7;
        Surface::BlitScaled(fVar5,fVar3 + 2.0,0,*(long *)(this + 0x118) + 0xc0,&local_80,4,
                            0xffffffff,0);
        fVar5 = fVar7 * 512.0 + fVar5;
      } while (fVar5 <= fVar6);
      local_c0 = *param_3;
    }
    local_bc = param_3[1];
    (**(code **)(**(long **)(this + 0xa0) + 0x10))
              (param_1,0x3f19999a,0x3f800000,*(long **)(this + 0xa0),&local_c0);
    if (0 < (int)(*(float *)(this + 0x1c) * 255.0)) {
      GetScreenRect();
      DrawFilledRect(aCStack_d0,(int)(*(float *)(this + 0x1c) * 255.0) - 0x100);
      lVar2 = GetBaseApp();
      *(float *)(this + 0x1c) = *(float *)(this + 0x1c) + (float)*(int *)(lVar2 + 0x308) / -1000.0;
    }
  }
  if (lVar1 == local_78) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
