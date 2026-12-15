/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Treasure::Render(CL_Vec2<float>, float) */

void __thiscall
Background_Treasure::Render(undefined8 param_1,Background_Treasure *this,float *param_3)

{
  TreasureHaze *pTVar1;
  undefined4 uVar2;
  long lVar3;
  CL_Rectf *pCVar4;
  long lVar5;
  uint uVar6;
  int iVar7;
  uint uVar8;
  float fVar9;
  float fVar10;
  float fVar11;
  float fVar12;
  float fVar13;
  CL_Rectf aCStack_100 [16];
  float local_f0;
  float local_ec;
  float local_e8;
  float local_e4;
  float local_e0;
  float local_dc;
  float local_d8;
  float local_d4;
  float local_d0;
  float local_cc;
  float local_c8;
  float local_c4;
  undefined8 local_c0;
  float local_b8;
  float fStack_b4;
  CL_Rectf aCStack_b0 [16];
  CL_Rectf aCStack_a0 [16];
  float local_90;
  float fStack_8c;
  long local_88;

  lVar3 = ___stack_chk_guard;
  local_88 = ___stack_chk_guard;
  if (this[0x9c] == (Background_Treasure)0x0) {
    GetScreenRect();
    pCVar4 = aCStack_b0;
    uVar6 = 0xf2d760ff;
  }
  else {
    GetScreenRect();
    pCVar4 = aCStack_a0;
    uVar6 = 0xf28224ff;
  }
  DrawFilledRect(pCVar4,uVar6);
  if (0.1 < (float)param_1) {
    local_b8 = *(float *)(this + 0x20) * 0.03125;
    fStack_b4 = *(float *)(this + 0x24) * 0.03125;
    local_c0 = 0;
    SurfaceAnim::BlitScaledAnim
              ((SurfaceAnim *)0x0,0,0,this + 0x130,0,0,&local_b8,0,0xffffffff,&local_c0,0,0,0,0);
    Background_Clouds::SortClouds(*(Background_Clouds **)(this + 0x120));
    local_c8 = *param_3;
    local_c4 = param_3[1];
    (**(code **)(**(long **)(this + 0x120) + 0x10))
              (param_1,0,0x3e4ccccd,*(long **)(this + 0x120),&local_c8);
    iVar7 = *(int *)(this + 0x1b8);
    if (4 < iVar7 + 2U) {
      uVar6 = 0;
      do {
        pTVar1 = (TreasureHaze *)(*(long *)(this + 0x1a0) + (ulong)uVar6 * 0x40);
        if (pTVar1[0x31] == (TreasureHaze)0x0) {
          TreasureHaze::Render(pTVar1);
          iVar7 = *(int *)(this + 0x1b8);
        }
        uVar6 = uVar6 + 1;
      } while (uVar6 < (uint)(iVar7 / 3));
    }
    local_d0 = *param_3;
    fVar12 = *(float *)(this + 0x20);
    fVar9 = *(float *)(this + 0x24);
    fVar13 = fVar12 / 1104.0;
    fVar10 = (float)(int)(local_d0 * -0.2 * *(float *)(this + 0x28));
    do {
      fVar11 = fVar10;
      fVar10 = fVar13 * 1104.0 + fVar11;
    } while (fVar10 < 0.0);
    uVar2 = 0x28ff00ff;
    if (this[0x9c] == (Background_Treasure)0x0) {
      uVar2 = 0xffffffff;
    }
    if (fVar11 <= fVar12) {
      do {
        local_90 = fVar13;
        fStack_8c = fVar13;
        Surface::BlitScaled(fVar11,fVar9 + 2.0 + fVar13 * -46.0 + 128.0,0,
                            *(undefined8 *)(this + 0x128),&local_90,4,uVar2,0);
        fVar11 = fVar13 * 1104.0 + fVar11;
      } while (fVar11 <= fVar12);
      local_d0 = *param_3;
    }
    local_cc = param_3[1];
    (**(code **)(**(long **)(this + 0x120) + 0x10))
              (param_1,0x3e4ccccd,0x3f000000,*(long **)(this + 0x120),&local_d0);
    local_d8 = *param_3;
    local_d4 = param_3[1];
    DrawHill(this,1,&local_d8);
    iVar7 = *(int *)(this + 0x1b8);
    uVar6 = iVar7 / 3;
    if (uVar6 < uVar6 * 2) {
      do {
        pTVar1 = (TreasureHaze *)(*(long *)(this + 0x1a0) + (ulong)uVar6 * 0x40);
        if (pTVar1[0x31] == (TreasureHaze)0x0) {
          TreasureHaze::Render(pTVar1);
          iVar7 = *(int *)(this + 0x1b8);
        }
        uVar6 = uVar6 + 1;
      } while (uVar6 < (uint)((iVar7 / 3) * 2));
    }
    local_e0 = *param_3;
    local_dc = param_3[1];
    (**(code **)(**(long **)(this + 0x120) + 0x10))
              (param_1,0x3f000000,0x3f333333,*(long **)(this + 0x120),&local_e0);
    local_e8 = *param_3;
    local_e4 = param_3[1];
    DrawHill(this,2,&local_e8);
    uVar8 = *(uint *)(this + 0x1b8);
    for (uVar6 = ((int)uVar8 / 3) * 2; uVar6 < uVar8; uVar6 = uVar6 + 1) {
      pTVar1 = (TreasureHaze *)(*(long *)(this + 0x1a0) + (ulong)uVar6 * 0x40);
      if (pTVar1[0x31] == (TreasureHaze)0x0) {
        TreasureHaze::Render(pTVar1);
        uVar8 = *(uint *)(this + 0x1b8);
      }
    }
    local_f0 = *param_3;
    local_ec = param_3[1];
    (**(code **)(**(long **)(this + 0x120) + 0x10))
              (param_1,0x3f333333,0x3f800000,*(long **)(this + 0x120),&local_f0);
    if (0 < (int)(*(float *)(this + 0x1c) * 255.0)) {
      GetScreenRect();
      DrawFilledRect(aCStack_100,(int)(*(float *)(this + 0x1c) * 255.0) - 0x100);
      lVar5 = GetBaseApp();
      *(float *)(this + 0x1c) = *(float *)(this + 0x1c) + (float)*(int *)(lVar5 + 0x308) / -1000.0;
    }
  }
  if (lVar3 == local_88) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
