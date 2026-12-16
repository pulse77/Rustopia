/* OnControlsChanged() */
void OnControlsChanged(void)
{
  int iVar1;
  char cVar2;
  bool bVar3;
  long lVar4;
  App *pAVar5;
  int *piVar6;
  Entity *pEVar7;
  Entity *pEVar8;
  long lVar9;
  undefined8 *puVar10;
  int iVar11;
  float fVar12;
  float fVar13;
  undefined1 auStack_140 [8];
  long local_138;
  undefined1 auStack_130 [8];
  long local_128;
  undefined1 auStack_120 [8];
  long local_118;
  undefined1 auStack_110 [8];
  long local_108;
  undefined1 auStack_100 [8];
  long local_f8;
  float local_f0;
  float fStack_ec;
  float local_e8;
  float fStack_e4;
  undefined1 auStack_e0 [8];
  long local_d8;
  float local_d0;
  float fStack_cc;
  float local_c8;
  float fStack_c4;
  float local_c0;
  float local_b8;
  float local_b0;
  float local_a8;
  undefined1 auStack_a0 [8];
  long local_98;
  undefined1 auStack_90 [8];
  long local_88;
  undefined1 auStack_80 [8];
  long local_78 [2];
  long local_68;
  lVar4 = ___stack_chk_guard;
  fVar13 = _DAT_015f8e2c;
  local_68 = ___stack_chk_guard;
                    /* try { // try from 009d293c to 00ad2963 has its CatchHandler @ 009d2a48 */
  pAVar5 = (App *)GetApp();
  FUN_010edbf8(local_78,"addJump",auStack_80);
  piVar6 = (int *)App::GetVar(pAVar5,(string *)local_78);
  if (*piVar6 == 0) {
    *piVar6 = 5;
    piVar6[4] = 0;
    if (*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
          **)(piVar6 + 10) !=
        (signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
         *)0x0) {
      boost::
      signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
      ::operator()(*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
                     **)(piVar6 + 10),(Variant *)piVar6);
    }
  }
  iVar11 = piVar6[4];
                    /* try { // try from 009d29a8 to 00ad29d7 has its CatchHandler @ 009d2adc */
  if ((undefined8 *)(local_78[0] + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_78[0] + -8);
    do {
      iVar1 = *piVar6;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar6,0x10);
      if (bVar3) {
        *piVar6 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_78[0] + -0x18));
    }
  }
  fVar12 = _DAT_015f8e2c * 0.1;
  if (iVar11 != 0) {
    fVar12 = fVar13 * 0.5;
  }
  pEVar7 = (Entity *)GetEntityRoot();
  FUN_010edbf8(&local_88,"TouchLeft",auStack_90);
  pEVar7 = (Entity *)Entity::GetEntityByName(pEVar7,(string *)&local_88);
  if ((undefined8 *)(local_88 + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_88 + -8);
    do {
      iVar11 = *piVar6;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar6,0x10);
      if (bVar3) {
        *piVar6 = iVar11 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar11 < 1) {
      operator_delete((undefined8 *)(local_88 + -0x18));
    }
  }
                    /* try { // try from 009d2a14 to 00ad2a23 has its CatchHandler @ 009d2a48 */
  pEVar8 = (Entity *)GetEntityRoot();
  FUN_010edbf8(&local_98,"TouchRight",auStack_a0);
  pEVar8 = (Entity *)Entity::GetEntityByName(pEVar8,(string *)&local_98);
  if ((undefined8 *)(local_98 + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_98 + -8);
    do {
      iVar11 = *piVar6;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar6,0x10);
      if (bVar3) {
        *piVar6 = iVar11 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar11 < 1) {
      operator_delete((undefined8 *)(local_98 + -0x18));
    }
  }
  if ((pEVar7 != (Entity *)0x0) && (pEVar8 != (Entity *)0x0)) {
    GetPos2DEntity(pEVar8);
                    /* try { // try from 009d2a64 to 00ad2a73 has its CatchHandler @ 009d2ae4 */
    GetSize2DEntity(pEVar8);
    GetPos2DEntity(pEVar7);
    GetSize2DEntity(pEVar7);
                    /* try { // try from 009d2aa0 to 00ad2acf has its CatchHandler @ 009d2ae0 */
    local_d0 = _DAT_015f8e2c * 0.5;
    fVar13 = ((local_a8 - local_b0) - (local_b8 + local_c0)) * 0.5;
    fStack_cc = fVar12;
    local_c8 = fVar13;
    fStack_c4 = local_d0;
    SetTouchPaddingEntity(pEVar7,&local_d0);
    pEVar7 = (Entity *)GetEntityRoot();
                    /* try { // try from 009d2ad0 to 00ad2ae7 has its CatchHandler @ 009d28e4 */
    FUN_010edbf8(&local_d8,"TouchRight",auStack_e0);
    lVar9 = Entity::GetEntityByName(pEVar7,(string *)&local_d8);
    if ((undefined8 *)(local_d8 + -0x18) != &DAT_016128d0) {
      piVar6 = (int *)(local_d8 + -8);
      do {
        iVar11 = *piVar6;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar6,0x10);
        if (bVar3) {
          *piVar6 = iVar11 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
                    /* try { // try from 009d2db4 to 00ad2ddb has its CatchHandler @ 009d2ec0 */
      } while (cVar2 != '\0');
      if (iVar11 < 1) {
        operator_delete((undefined8 *)(local_d8 + -0x18));
                    /* try { // try from 009d2e20 to 00ad2e4f has its CatchHandler @ 009d2f54 */
      }
    }
    if (lVar9 != 0) {
      local_e8 = _DAT_015f8e2c * 0.5;
      local_f0 = fVar13;
      fStack_ec = fVar12;
      fStack_e4 = local_e8;
      SetTouchPaddingEntity(lVar9,&local_f0);
    }
    pAVar5 = (App *)GetApp();
    FUN_010edbf8(&local_f8,"addJump",auStack_100);
    piVar6 = (int *)App::GetVar(pAVar5,(string *)&local_f8);
    if (*piVar6 == 0) {
      *piVar6 = 5;
      piVar6[4] = 0;
      if (*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
            **)(piVar6 + 10) !=
          (signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
           *)0x0) {
        boost::
        signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
        ::operator()(*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
                       **)(piVar6 + 10),(Variant *)piVar6);
      }
    }
    iVar11 = piVar6[4];
    if ((undefined8 *)(local_f8 + -0x18) != &DAT_016128d0) {
      piVar6 = (int *)(local_f8 + -8);
      do {
        iVar1 = *piVar6;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar6,0x10);
        if (bVar3) {
          *piVar6 = iVar1 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar1 < 1) {
        operator_delete((undefined8 *)(local_f8 + -0x18));
      }
    }
    if (iVar11 == 0) {
      FUN_010edbf8(&local_128,"JumpWideButton",auStack_130);
      pEVar7 = (Entity *)GetEntityRoot();
      DisableEntityButtonByName((string *)&local_128,pEVar7);
      if ((undefined8 *)(local_128 + -0x18) != &DAT_016128d0) {
        piVar6 = (int *)(local_128 + -8);
        do {
          iVar11 = *piVar6;
          cVar2 = '\x01';
          bVar3 = (bool)ExclusiveMonitorPass(piVar6,0x10);
          if (bVar3) {
            *piVar6 = iVar11 + -1;
            cVar2 = ExclusiveMonitorsStatus();
          }
        } while (cVar2 != '\0');
                    /* try { // try from 009d2edc to 00ad2eeb has its CatchHandler @ 009d2f5c */
        if (iVar11 < 1) {
          operator_delete((undefined8 *)(local_128 + -0x18));
        }
      }
      pEVar7 = (Entity *)GetEntityRoot();
      FUN_010edbf8(&local_138,"JumpWideButton",auStack_140);
      pEVar7 = (Entity *)Entity::GetEntityByName(pEVar7,(string *)&local_138);
      SetVisibleEntity(pEVar7,false);
      puVar10 = (undefined8 *)(local_138 + -0x18);
      if (puVar10 == &DAT_016128d0) goto LAB_009d2ca0;
      piVar6 = (int *)(local_138 + -8);
      do {
        iVar11 = *piVar6;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar6,0x10);
        if (bVar3) {
          *piVar6 = iVar11 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
    }
    else {
      FUN_010edbf8(&local_108,"JumpWideButton",auStack_110);
      pEVar7 = (Entity *)GetEntityRoot();
      EnableEntityButtonByName((string *)&local_108,pEVar7);
      if ((undefined8 *)(local_108 + -0x18) != &DAT_016128d0) {
        piVar6 = (int *)(local_108 + -8);
        do {
          iVar11 = *piVar6;
          cVar2 = '\x01';
          bVar3 = (bool)ExclusiveMonitorPass(piVar6,0x10);
          if (bVar3) {
            *piVar6 = iVar11 + -1;
            cVar2 = ExclusiveMonitorsStatus();
          }
        } while (cVar2 != '\0');
        if (iVar11 < 1) {
          operator_delete((undefined8 *)(local_108 + -0x18));
        }
      }
      pEVar7 = (Entity *)GetEntityRoot();
      FUN_010edbf8(&local_118,"JumpWideButton",auStack_120);
      pEVar7 = (Entity *)Entity::GetEntityByName(pEVar7,(string *)&local_118);
      SetVisibleEntity(pEVar7,true);
      puVar10 = (undefined8 *)(local_118 + -0x18);
      if (puVar10 == &DAT_016128d0) goto LAB_009d2ca0;
      piVar6 = (int *)(local_118 + -8);
      do {
        iVar11 = *piVar6;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar6,0x10);
        if (bVar3) {
          *piVar6 = iVar11 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
    }
    if (iVar11 < 1) {
      operator_delete(puVar10);
    }
  }
LAB_009d2ca0:
  if (lVar4 == local_68) {
    return;
  }
  __stack_chk_fail();
}