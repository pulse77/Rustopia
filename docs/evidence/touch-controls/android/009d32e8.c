/* UpdateTouchControlPositions() */
void UpdateTouchControlPositions(void)
{
  int iVar1;
  char cVar2;
  bool bVar3;
  long lVar4;
  GameLogicComponent *this;
  ulong uVar5;
  long lVar6;
  Entity *pEVar7;
  Entity *pEVar8;
  Entity *pEVar9;
  Entity *pEVar10;
  Entity *pEVar11;
  Entity *pEVar12;
  Entity *pEVar13;
  int *piVar14;
  float fVar15;
  float fVar16;
  float fVar17;
  CL_Vec2 local_120 [4];
  float local_11c;
  float local_114;
  float local_10c;
  float local_104;
  float local_fc;
  undefined1 auStack_f8 [8];
  long local_f0;
  undefined1 auStack_e8 [8];
  long local_e0;
  undefined1 auStack_d8 [8];
  long local_d0;
  undefined1 auStack_c8 [8];
  long local_c0;
  undefined1 auStack_b8 [8];
  long local_b0;
  undefined1 auStack_a8 [8];
  long local_a0;
  undefined1 auStack_98 [8];
  long local_90;
  undefined1 auStack_88 [8];
  long local_80;
  long local_78;
  lVar4 = ___stack_chk_guard;
                    /* try { // try from 009d32ec to 00ad33db has its CatchHandler @ 009d3294 */
  local_78 = ___stack_chk_guard;
  this = (GameLogicComponent *)GetGameLogic();
  uVar5 = GameLogicComponent::IsTradeMenuActive(this);
  if ((uVar5 & 1) != 0) {
    lVar6 = GetGameLogic();
    TradeMenu::OnInventoryMoved(*(TradeMenu **)(lVar6 + 0x218));
  }
  pEVar7 = (Entity *)GetEntityRoot();
  FUN_010edbf8(&local_80,"TouchControlsBG",auStack_88);
  pEVar7 = (Entity *)Entity::GetEntityByName(pEVar7,(string *)&local_80);
  if ((undefined8 *)(local_80 + -0x18) != &DAT_016128d0) {
    piVar14 = (int *)(local_80 + -8);
    do {
      iVar1 = *piVar14;
                    /* try { // try from 009d3684 to 00ad36c3 has its CatchHandler @ 009d4b88 */
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar14,0x10);
      if (bVar3) {
        *piVar14 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
                    /* try { // try from 009d37a0 to 00ad37df has its CatchHandler @ 009d4c00 */
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_80 + -0x18));
    }
  }
  if (pEVar7 != (Entity *)0x0) {
    FUN_010edbf8(&local_90,"TouchLeft",auStack_98);
    pEVar8 = (Entity *)Entity::GetEntityByName(pEVar7,(string *)&local_90);
    if ((undefined8 *)(local_90 + -0x18) != &DAT_016128d0) {
      piVar14 = (int *)(local_90 + -8);
      do {
        iVar1 = *piVar14;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar14,0x10);
        if (bVar3) {
          *piVar14 = iVar1 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar1 < 1) {
        operator_delete((undefined8 *)(local_90 + -0x18));
      }
    }
    FUN_010edbf8(&local_a0,"TouchRight",auStack_a8);
    pEVar9 = (Entity *)Entity::GetEntityByName(pEVar7,(string *)&local_a0);
    if ((undefined8 *)(local_a0 + -0x18) != &DAT_016128d0) {
      piVar14 = (int *)(local_a0 + -8);
      do {
        iVar1 = *piVar14;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar14,0x10);
        if (bVar3) {
          *piVar14 = iVar1 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar1 < 1) {
        operator_delete((undefined8 *)(local_a0 + -0x18));
      }
    }
    FUN_010edbf8(&local_b0,"JumpButton",auStack_b8);
    pEVar10 = (Entity *)Entity::GetEntityByName(pEVar7,(string *)&local_b0);
    if ((undefined8 *)(local_b0 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 009d36dc to 00ad36ef has its CatchHandler @ 009d4f78 */
      piVar14 = (int *)(local_b0 + -8);
      do {
        iVar1 = *piVar14;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar14,0x10);
        if (bVar3) {
          *piVar14 = iVar1 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
                    /* try { // try from 009d3800 to 00ad3813 has its CatchHandler @ 009d4f88 */
      if (iVar1 < 1) {
        operator_delete((undefined8 *)(local_b0 + -0x18));
      }
    }
    FUN_010edbf8(&local_c0,"JumpWideButton",auStack_c8);
    pEVar11 = (Entity *)Entity::GetEntityByName(pEVar7,(string *)&local_c0);
    if ((undefined8 *)(local_c0 + -0x18) != &DAT_016128d0) {
      piVar14 = (int *)(local_c0 + -8);
                    /* try { // try from 009d370c to 00ad374f has its CatchHandler @ 009d4bc0 */
      do {
        iVar1 = *piVar14;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar14,0x10);
        if (bVar3) {
          *piVar14 = iVar1 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar1 < 1) {
        operator_delete((undefined8 *)(local_c0 + -0x18));
      }
    }
    FUN_010edbf8(&local_d0,"PunchButton",auStack_d8);
    pEVar7 = (Entity *)Entity::GetEntityByName(pEVar7,(string *)&local_d0);
    if ((undefined8 *)(local_d0 + -0x18) != &DAT_016128d0) {
      piVar14 = (int *)(local_d0 + -8);
      do {
        iVar1 = *piVar14;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar14,0x10);
        if (bVar3) {
          *piVar14 = iVar1 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar1 < 1) {
        operator_delete((undefined8 *)(local_d0 + -0x18));
      }
    }
    pEVar12 = (Entity *)GetEntityRoot();
    FUN_010edbf8(&local_e0,"ToolSelectMenu",auStack_e8);
    pEVar12 = (Entity *)Entity::GetEntityByName(pEVar12,(string *)&local_e0);
    if ((undefined8 *)(local_e0 + -0x18) != &DAT_016128d0) {
      piVar14 = (int *)(local_e0 + -8);
      do {
        iVar1 = *piVar14;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar14,0x10);
        if (bVar3) {
          *piVar14 = iVar1 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar1 < 1) {
        operator_delete((undefined8 *)(local_e0 + -0x18));
      }
    }
    pEVar13 = (Entity *)GetEntityRoot();
    FUN_010edbf8(&local_f0,"ItemsParent",auStack_f8);
    pEVar13 = (Entity *)Entity::GetEntityByName(pEVar13,(string *)&local_f0);
    if ((undefined8 *)(local_f0 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 009d3770 to 00ad3783 has its CatchHandler @ 009d4f80 */
      piVar14 = (int *)(local_f0 + -8);
      do {
        iVar1 = *piVar14;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar14,0x10);
        if (bVar3) {
          *piVar14 = iVar1 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar1 < 1) {
        operator_delete((undefined8 *)(local_f0 + -0x18));
      }
    }
    GetSize2DEntity(pEVar8);
    GetSize2DEntity(pEVar10);
    GetPos2DEntity(pEVar13);
    GetSize2DEntity(pEVar12);
    fVar15 = (float)GetScreenSizeYf();
    fVar16 = local_104;
    if (local_104 <= local_fc) {
      fVar16 = local_fc;
    }
    if (local_10c <= fVar15 - local_114) {
      fVar15 = local_10c + local_114;
    }
    fVar17 = (fVar15 - fVar16) + ABS(fVar16 - local_fc) * 0.5;
    fVar15 = (fVar15 - fVar16) + ABS(fVar16 - local_104) * 0.5;
    GetPos2DEntity(pEVar8);
    local_11c = fVar17;
    SetPos2DEntity(pEVar8,local_120);
    GetPos2DEntity(pEVar9);
    local_11c = fVar17;
                    /* try { // try from 009d35b4 to 00ad35f3 has its CatchHandler @ 009d35b4
    SetPos2DEntity(pEVar9,local_120);
    iPadMapY(0.0);
    if (pEVar10 != (Entity *)0x0) {
      GetPos2DEntity(pEVar10);
      local_11c = fVar15;
      SetPos2DEntity(pEVar10,local_120);
    }
                    /* try { // try from 009d35f4 to 00ad3607 has its CatchHandler @ 009d4f68 */
    GetPos2DEntity(pEVar11);
    local_11c = fVar15;
                    /* try { // try from 009d360c to 00ad364b has its CatchHandler @ 009d4b48 */
    SetPos2DEntity(pEVar11,local_120);
    if (pEVar7 != (Entity *)0x0) {
      GetPos2DEntity(pEVar7);
      local_11c = fVar15;
      SetPos2DEntity(pEVar7,local_120);
    }
  }
  if (lVar4 != local_78) {
    __stack_chk_fail();
  }
                    /* try { // try from 009d366c to 00ad367f has its CatchHandler @ 009d4f70 */
  return;
}