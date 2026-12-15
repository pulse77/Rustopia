/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Night::Update() */

void __thiscall Background_Night::Update(Background_Night *this)

{
  long lVar1;
  undefined4 uVar2;
  long lVar3;
  uint uVar4;
  long lVar5;
  GameLogicComponent *pGVar6;
  undefined4 *puVar7;
  long lVar8;
  long lVar9;
  float fVar10;
  float fVar11;
  NightStar *pNVar16;
  float fVar12;
  float fVar13;
  float fVar14;
  float fVar15;
  float local_c4;
  undefined4 local_a8;
  undefined4 local_a4;
  undefined4 local_a0;
  undefined4 local_9c;
  undefined4 local_98;
  undefined4 local_94;
  float local_90;
  float fStack_8c;
  long local_88;

  lVar3 = ___stack_chk_guard;
  local_88 = ___stack_chk_guard;
  fVar12 = *(float *)(this + 0x20);
  lVar5 = GetBaseApp();
  fVar13 = (float)*(int *)(lVar5 + 0x308) / 1000.0;
  lVar5 = 0;
  lVar8 = -0x15e0;
  local_c4 = 120.0;
  do {
    lVar9 = *(long *)(this + 0x1f8);
    lVar1 = lVar9 + lVar8;
    uVar4 = *(uint *)(lVar1 + 0x15e0);
    if (uVar4 < 8) {
      fVar10 = *(float *)(lVar1 + 0x15ec) + fVar13 * *(float *)(lVar1 + 0x15f4);
      if (360.0 <= fVar10) {
        fVar10 = fVar10 + -360.0;
      }
      *(float *)(lVar1 + 0x15ec) = fVar10;
      if (fVar10 < 0.0) {
        *(undefined4 *)(lVar1 + 0x15ec) = 0;
      }
    }
    else if (uVar4 == 0xffffffff) {
      fVar10 = *(float *)(lVar9 + lVar8 + 0x15ec) - fVar13;
      *(float *)(lVar9 + lVar8 + 0x15ec) = fVar10;
      if (fVar10 <= 0.0) {
        local_a8 = *(undefined4 *)(this + 0xa8);
        uVar2 = *(undefined4 *)(this + 0x9c);
        puVar7 = &local_a8;
        local_a4 = *(undefined4 *)(this + 0xac);
                    /* WARNING: Load size is inaccurate */
        pNVar16._0_4_ = *(NightStar **)(this + 0xa4);
LAB_00afd25c:
        NightStar::InitComet(pNVar16._0_4_,lVar9 + lVar5,uVar2,puVar7);
      }
    }
    else if (uVar4 == 10) {
      fVar10 = *(float *)(this + 0xac);
      fVar15 = *(float *)(this + 0xa8);
      fVar14 = (*(float *)(this + 0xa4) * 3.1415927) / 180.0;
      fVar11 = cosf(fVar14);
      fVar14 = sinf(fVar14);
      fStack_8c = fVar10 + fVar12 * 0.25 * fVar14;
      local_98 = *(undefined4 *)(lVar9 + lVar8 + 0x15e4);
      local_94 = *(undefined4 *)(lVar9 + lVar8 + 0x15e8);
      local_90 = fVar15 + fVar12 * 0.25 * fVar11;
      fVar11 = (float)AngleBetweenPointsInDegrees(&local_90,&local_98);
      fVar10 = fVar11 + 360.0;
      if (0.0 <= fVar11) {
        fVar10 = fVar11;
      }
      if (360.0 <= fVar10) {
        fVar10 = fVar10 + -360.0;
      }
      TurnAngleToward_Degrees
                ((float *)(*(long *)(this + 0x1f8) + lVar5 + 0xc),fVar10,fVar13 * 120.0);
      lVar9 = *(long *)(this + 0x1f8);
      lVar1 = lVar9 + lVar8;
      fVar11 = (*(float *)(lVar1 + 0x15ec) * 3.1415927) / 180.0;
      fVar10 = cosf(fVar11);
      fVar14 = *(float *)(lVar1 + 0x15e4) + (fVar12 / 5.0) * fVar13 * fVar10;
      *(float *)(lVar1 + 0x15e4) = fVar14;
      fVar10 = sinf(fVar11);
      *(float *)(lVar1 + 0x15e8) = *(float *)(lVar1 + 0x15e8) + (fVar12 / 5.0) * fVar13 * fVar10;
      fVar10 = *(float *)(lVar1 + 0x15f0) - fVar13 * 3.0;
      *(float *)(lVar1 + 0x15f0) = fVar10;
      if ((fVar10 <= 0.0) || (fVar14 < fVar12 / -10.0)) {
        local_a0 = *(undefined4 *)(this + 0xa8);
        uVar2 = *(undefined4 *)(this + 0x9c);
        puVar7 = &local_a0;
        local_9c = *(undefined4 *)(this + 0xac);
                    /* WARNING: Load size is inaccurate */
        pNVar16._0_4_ = *(NightStar **)(this + 0xa4);
        goto LAB_00afd25c;
      }
    }
    lVar5 = lVar5 + 0x1c;
    lVar8 = lVar8 + 0x1c;
  } while (lVar8 != 0);
  if (*(int *)(this + 0x9c) == 0x10) {
    pGVar6 = (GameLogicComponent *)GetGameLogic();
    uVar4 = GameLogicComponent::TimeGetAsSecondsSinceMidnight(pGVar6);
    local_c4 = 86400.0;
  }
  else {
    if (*(int *)(this + 0x9c) != 0x11) goto LAB_00afd2e4;
    pGVar6 = (GameLogicComponent *)GetGameLogic();
    uVar4 = GameLogicComponent::TimeGetAsSecondsSinceMidnight(pGVar6);
    uVar4 = uVar4 % 0x78;
  }
  *(float *)(this + 0xa0) = ((float)(int)uVar4 * 100.0) / local_c4;
LAB_00afd2e4:
  if (lVar3 == local_88) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
