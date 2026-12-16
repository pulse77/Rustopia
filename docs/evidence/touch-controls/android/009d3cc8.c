/* AddTouchControls(Entity*) */
void AddTouchControls(Entity *param_1)
{
  char cVar1;
  bool bVar2;
  long lVar3;
  int iVar4;
  undefined4 uVar5;
  Entity *pEVar6;
  Entity *pEVar7;
  TouchHandlerArcadeComponent *pTVar8;
  TouchHandlerComponent *this;
  int *piVar9;
  float fVar10;
  float fVar11;
  float fVar12;
  float fVar13;
  undefined4 local_1f0;
  float local_1ec;
  undefined4 local_1e8;
  float local_1e4;
  float local_1e0 [2];
  undefined1 auStack_1d8 [8];
  long local_1d0;
  undefined1 auStack_1c8 [8];
  long local_1c0;
  undefined4 local_1b8;
  float local_1b4;
  undefined4 local_1b0;
  float local_1ac;
  float local_1a8 [2];
  undefined1 auStack_1a0 [8];
  long local_198;
  undefined1 auStack_190 [8];
  long local_188;
  float local_180;
  float fStack_17c;
  float local_178;
  undefined4 local_174;
  CL_Vec2 aCStack_170 [8];
  float local_168 [2];
  undefined1 auStack_160 [8];
  long local_158;
  undefined1 auStack_150 [8];
  long local_148;
  float local_140 [2];
  undefined1 auStack_138 [8];
  long local_130;
  undefined1 auStack_128 [8];
  long local_120 [2];
  float local_110 [2];
  undefined1 auStack_108 [8];
  long local_100;
  undefined1 auStack_f8 [8];
  long local_f0;
  float local_e8;
  undefined1 auStack_e0 [8];
  long local_d8;
  undefined8 local_d0;
  undefined4 local_c8;
  undefined4 uStack_c4;
  long local_c0;
  undefined4 local_b8;
  undefined4 uStack_b4;
  long local_a8;
  lVar3 = ___stack_chk_guard;
                    /* try { // try from 009d3cdc to 00ad3d1f has its CatchHandler @ 009d4d78 */
  local_a8 = ___stack_chk_guard;
  GetPos2DEntity(param_1);
  local_c8 = local_b8;
  uStack_c4 = uStack_b4;
  PrintVector2(&local_c0,&local_c8);
  LogMsg("Parentpos is %s",local_c0);
                    /* try { // try from 009d3d3c to 00ad3d4f has its CatchHandler @ 009d50f0 */
  if ((undefined8 *)(local_c0 + -0x18) != &DAT_016128d0) {
    piVar9 = (int *)(local_c0 + -8);
    do {
      iVar4 = *piVar9;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar9,0x10);
      if (bVar2) {
        *piVar9 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_c0 + -0x18));
    }
  }
  local_d0 = 0;
  SetPos2DEntity(param_1,(CL_Vec2 *)&local_d0);
  pEVar6 = operator_new(0x118);
                    /* try { // try from 009d3d6c to 00ad3daf has its CatchHandler @ 009d4db8 */
  FUN_010edbf8(&local_d8,"TouchControlsBG",auStack_e0);
  Entity::Entity(pEVar6,&local_d8);
  pEVar6 = (Entity *)Entity::AddEntity(param_1,pEVar6);
  if ((undefined8 *)(local_d8 + -0x18) != &DAT_016128d0) {
    piVar9 = (int *)(local_d8 + -8);
    do {
                    /* try { // try from 009d430c to 00ad433b has its CatchHandler @ 009d4ad8 */
      iVar4 = *piVar9;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar9,0x10);
      if (bVar2) {
        *piVar9 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_d8 + -0x18));
    }
  }
  fVar13 = DAT_015f8da8;
                    /* try { // try from 009d3dcc to 00ad3ddf has its CatchHandler @ 009d50f8 */
  iPadMap(30.0,30.0);
  fVar10 = DAT_015f8dcc;
  fVar11 = (fVar13 - local_e8) * 0.5 - local_e8;
  _DAT_015f8e2c = fVar11;
                    /* try { // try from 009d3dfc to 00ad3e3f has its CatchHandler @ 009d4df8 */
  FUN_010edbf8(&local_f0,"TouchLeft",auStack_f8);
  FUN_010edbf8(&local_100,"interface/large/left_arrow.rttex",auStack_108);
  fVar10 = -fVar10;
  pEVar7 = (Entity *)CreateOverlayEntity(local_e8,fVar10,pEVar6,&local_f0,&local_100);
  if ((undefined8 *)(local_100 + -0x18) != &DAT_016128d0) {
    piVar9 = (int *)(local_100 + -8);
    do {
      iVar4 = *piVar9;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar9,0x10);
      if (bVar2) {
        *piVar9 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
                    /* try { // try from 009d433c to 00ad434f has its CatchHandler @ 009d52bc */
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_100 + -0x18));
    }
  }
  if ((undefined8 *)(local_f0 + -0x18) != &DAT_016128d0) {
    piVar9 = (int *)(local_f0 + -8);
    do {
      iVar4 = *piVar9;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar9,0x10);
      if (bVar2) {
        *piVar9 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_f0 + -0x18));
    }
  }
  pTVar8 = operator_new(0x108);
                    /* try { // try from 009d3e5c to 00ad3e6f has its CatchHandler @ 009d5100 */
  TouchHandlerArcadeComponent::TouchHandlerArcadeComponent(pTVar8);
  Entity::AddComponent(pEVar7,(EntityComponent *)pTVar8);
  SetAlignmentEntity(pEVar7,0);
                    /* try { // try from 009d3e88 to 00ad3ecb has its CatchHandler @ 009d4e38 */
  local_110[1] = 500.0;
  local_110[0] = fVar11;
  EntitySetScaleBySize(pEVar7,local_110,1,1);
  MakeButtonEmitVirtualGameKeyAdvanced(pEVar7,0x7a126);
  GetSize2DEntity(pEVar7);
  FUN_010edbf8(local_120,"TouchRight",auStack_128);
  FUN_010edbf8(&local_130,"interface/large/right_arrow.rttex",auStack_138);
                    /* try { // try from 009d3ee8 to 00ad3efb has its CatchHandler @ 009d5108 */
  pEVar7 = (Entity *)CreateOverlayEntity(fVar13 - local_e8,fVar10,pEVar6,local_120,&local_130);
  if ((undefined8 *)(local_130 + -0x18) != &DAT_016128d0) {
    piVar9 = (int *)(local_130 + -8);
    do {
                    /* try { // try from 009d4378 to 00ad4383 has its CatchHandler @ 009d5378 */
      iVar4 = *piVar9;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar9,0x10);
      if (bVar2) {
        *piVar9 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_130 + -0x18));
    }
  }
                    /* try { // try from 009d3f14 to 00ad3f57 has its CatchHandler @ 009d4e78 */
  if ((undefined8 *)(local_120[0] + -0x18) != &DAT_016128d0) {
    piVar9 = (int *)(local_120[0] + -8);
    do {
      iVar4 = *piVar9;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar9,0x10);
      if (bVar2) {
        *piVar9 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_120[0] + -0x18));
    }
  }
  pTVar8 = operator_new(0x108);
  TouchHandlerArcadeComponent::TouchHandlerArcadeComponent(pTVar8);
  Entity::AddComponent(pEVar7,(EntityComponent *)pTVar8);
  SetAlignmentEntity(pEVar7,3);
  local_140[1] = 500.0;
  local_140[0] = fVar11;
  EntitySetScaleBySize(pEVar7,local_140,1,1);
  MakeButtonEmitVirtualGameKeyAdvanced(pEVar7,0x7a127);
                    /* try { // try from 009d3f74 to 00ad3f87 has its CatchHandler @ 009d5110 */
  GetScreenSizeXf();
  FUN_010edbf8(&local_148,"JumpWideButton",auStack_150);
  FUN_010edbf8(&local_158,"interface/large/jump_wide_icon.rttex",auStack_160);
                    /* try { // try from 009d3fa0 to 00ad3fe3 has its CatchHandler @ 009d4eb8 */
  pEVar7 = (Entity *)CreateOverlayEntity(fVar13 * 0.5,fVar10,pEVar6,&local_148,&local_158);
  if ((undefined8 *)(local_158 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 009d43b0 to 00ad43df has its CatchHandler @ 009d5364 */
    piVar9 = (int *)(local_158 + -8);
    do {
      iVar4 = *piVar9;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar9,0x10);
      if (bVar2) {
        *piVar9 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_158 + -0x18));
    }
  }
  if ((undefined8 *)(local_148 + -0x18) != &DAT_016128d0) {
    piVar9 = (int *)(local_148 + -8);
                    /* try { // try from 009d43e0 to 00ad4fd3 has its CatchHandler @ 009d35b4 */
    do {
      iVar4 = *piVar9;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar9,0x10);
      if (bVar2) {
        *piVar9 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_148 + -0x18));
    }
  }
  this = operator_new(0xd8);
  TouchHandlerComponent::TouchHandlerComponent(this);
  Entity::AddComponent(pEVar7,(EntityComponent *)this);
  local_168[0] = fVar11 + fVar11;
                    /* try { // try from 009d4000 to 00ad4013 has its CatchHandler @ 009d5118 */
  local_168[1] = 500.0;
                    /* try { // try from 009d4014 to 00ad401f has its CatchHandler @ 009d5120 */
  EntitySetScaleBySize(pEVar7,local_168,1,1);
  GetScale2DEntity(pEVar7);
  SetScale2DEntity(pEVar7,aCStack_170);
                    /* try { // try from 009d4038 to 00ad404b has its CatchHandler @ 009d516c */
  SetAlignmentEntity(pEVar7,2);
  MakeButtonEmitVirtualGameKeyAdvanced(pEVar7,0x7a158);
                    /* try { // try from 009d404c to 00ad408b has its CatchHandler @ 009d4ef8 */
  local_180 = fVar11 / 3.5;
  fStack_17c = fVar11 / 5.0;
  local_174 = 0;
  local_178 = local_180;
  SetTouchPaddingEntity(pEVar7,&local_180);
  fVar12 = DAT_015f8da8 + DAT_015f8da0;
  fVar11 = (float)GetScreenSizeXf();
  fVar11 = fVar11 - fVar12;
  iVar4 = GetScreenSizeX();
  fVar13 = fVar11 * 0.7;
  if (iVar4 < 0x641) {
    fVar13 = fVar11;
  }
                    /* try { // try from 009d40a0 to 00ad40b3 has its CatchHandler @ 009d5174 */
  FUN_010edbf8(&local_188,"JumpButton",auStack_190);
                    /* try { // try from 009d40b4 to 00ad40f3 has its CatchHandler @ 009d4f30 */
  FUN_010edbf8(&local_198,"interface/large/jump_icon.rttex",auStack_1a0);
  fVar12 = fVar12 + fVar13 * 0.5;
  pEVar7 = (Entity *)CreateOverlayEntity(fVar12 - fVar13 * 0.25,fVar10,pEVar6,&local_188,&local_198)
  ;
  if ((undefined8 *)(local_198 + -0x18) != &DAT_016128d0) {
    piVar9 = (int *)(local_198 + -8);
    do {
      iVar4 = *piVar9;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar9,0x10);
      if (bVar2) {
        *piVar9 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_198 + -0x18));
    }
  }
                    /* try { // try from 009d4108 to 00ad411b has its CatchHandler @ 009d517c */
  if ((undefined8 *)(local_188 + -0x18) != &DAT_016128d0) {
    piVar9 = (int *)(local_188 + -8);
    do {
      iVar4 = *piVar9;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar9,0x10);
      if (bVar2) {
        *piVar9 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_188 + -0x18));
    }
  }
  pTVar8 = operator_new(0x108);
                    /* try { // try from 009d411c to 00ad414b has its CatchHandler @ 009d4a68 */
  TouchHandlerArcadeComponent::TouchHandlerArcadeComponent(pTVar8);
  fVar11 = fVar13 * 0.5 * 0.8;
  Entity::AddComponent(pEVar7,(EntityComponent *)pTVar8);
                    /* try { // try from 009d414c to 00ad415f has its CatchHandler @ 009d5184 */
  local_1a8[1] = 500.0;
  local_1a8[0] = fVar11;
  EntitySetScaleBySize(pEVar7,local_1a8,1,1);
  SetAlignmentEntity(pEVar7,5);
  MakeButtonEmitVirtualGameKeyAdvanced(pEVar7,0x7a158);
  local_1b8 = 0;
                    /* try { // try from 009d4188 to 00ad4193 has its CatchHandler @ 009d5370 */
  local_1b0 = 0;
  local_1b4 = fVar11 * 0.25;
  local_1ac = fVar11 * 0.5;
  SetTouchPaddingEntity(pEVar7,&local_1b8);
  FUN_010edbf8(&local_1c0,"PunchButton",auStack_1c8);
  FUN_010edbf8(&local_1d0,"interface/large/punch_icon.rttex",auStack_1d8);
                    /* try { // try from 009d41c0 to 00ad41ef has its CatchHandler @ 009d535c */
  pEVar7 = (Entity *)CreateOverlayEntity(fVar13 * 0.25 + fVar12,fVar10,pEVar6,&local_1c0,&local_1d0)
  ;
  if ((undefined8 *)(local_1d0 + -0x18) != &DAT_016128d0) {
    piVar9 = (int *)(local_1d0 + -8);
    do {
      iVar4 = *piVar9;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar9,0x10);
      if (bVar2) {
        *piVar9 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_1d0 + -0x18));
    }
  }
  if ((undefined8 *)(local_1c0 + -0x18) != &DAT_016128d0) {
    piVar9 = (int *)(local_1c0 + -8);
    do {
      iVar4 = *piVar9;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar9,0x10);
      if (bVar2) {
        *piVar9 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_1c0 + -0x18));
    }
  }
                    /* try { // try from 009d4200 to 00ad4213 has its CatchHandler @ 009d5218 */
  pTVar8 = operator_new(0x108);
  TouchHandlerArcadeComponent::TouchHandlerArcadeComponent(pTVar8);
                    /* try { // try from 009d4214 to 00ad4243 has its CatchHandler @ 009d4aa0 */
  Entity::AddComponent(pEVar7,(EntityComponent *)pTVar8);
  local_1e0[1] = 500.0;
  local_1e0[0] = fVar11;
  EntitySetScaleBySize(pEVar7,local_1e0,1,1);
  SetAlignmentEntity(pEVar7,5);
                    /* try { // try from 009d4244 to 00ad4257 has its CatchHandler @ 009d5220 */
  MakeButtonEmitVirtualGameKeyAdvanced(pEVar7,0x7a12e);
  local_1f0 = 0;
  local_1e8 = 0;
  local_1ec = fVar11 * 0.25;
  local_1e4 = fVar11 * 0.5;
  SetTouchPaddingEntity(pEVar7,&local_1f0);
  Entity::MoveEntityToBottomByAddress(param_1,pEVar6);
  OnControlsChanged();
  UpdateTouchControlPositions();
  uVar5 = GetTiming();
                    /* try { // try from 009d4280 to 00ad428b has its CatchHandler @ 009d5374 */
  FadeInEntity(0x3f000000,pEVar6,1,500,0x32,uVar5);
  if (lVar3 != local_a8) {
    __stack_chk_fail();
  }
                    /* try { // try from 009d42b8 to 00ad42e7 has its CatchHandler @ 009d5360 */
  return;
}