/* GameMenuCreate(Entity*) */
Entity * GameMenuCreate(Entity *param_1)
{
  long *plVar1;
  int iVar2;
  char cVar3;
  bool bVar4;
  int iVar5;
  long lVar6;
  ulong uVar7;
  App *pAVar8;
  undefined4 *puVar9;
  GameLogicComponent *this;
  Entity *pEVar10;
  CustomInputComponent *this_00;
  long lVar11;
  undefined8 uVar12;
  int *piVar13;
  float fVar14;
  undefined1 auStack_128 [8];
  long local_120;
  undefined1 auStack_118 [8];
  long local_110;
  slot<boost::function<void(VariantList*)>> asStack_108 [8];
  long *local_100;
  ulong local_f8;
  undefined1 auStack_f0 [24];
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
  long local_80 [2];
  connection acStack_70 [24];
  long local_58;
  lVar6 = ___stack_chk_guard;
  local_58 = ___stack_chk_guard;
  uVar7 = IsBaseAppInitted();
  if ((uVar7 & 1) != 0) {
    KillGenericDialogMenu((Entity *)0x0,true,false);
    KillStoreMenu();
    KillCommunityHubMenu();
  }
  if (g_forceGUIReset != '\0') {
    g_forceGUIReset = '\0';
    FUN_010edbf8(local_80,&DAT_01121a47,auStack_88);
    LogToConsoleSafe(local_80);
    if ((undefined8 *)(local_80[0] + -0x18) != &DAT_016128d0) {
      piVar13 = (int *)(local_80[0] + -8);
      do {
        iVar5 = *piVar13;
        cVar3 = '\x01';
        bVar4 = (bool)ExclusiveMonitorPass(piVar13,0x10);
        if (bVar4) {
          *piVar13 = iVar5 + -1;
          cVar3 = ExclusiveMonitorsStatus();
        }
      } while (cVar3 != '\0');
      if (iVar5 < 1) {
        operator_delete((undefined8 *)(local_80[0] + -0x18));
      }
    }
    pAVar8 = (App *)GetApp();
    FUN_010edbf8(&local_90,"defaultScrollProgress",auStack_98);
    puVar9 = (undefined4 *)App::GetVar(pAVar8,(string *)&local_90);
    *puVar9 = 1;
    puVar9[4] = 0;
    if (*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
          **)(puVar9 + 10) !=
        (signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
         *)0x0) {
      boost::
      signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
      ::operator()(*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
                     **)(puVar9 + 10),(Variant *)puVar9);
    }
    if ((undefined8 *)(local_90 + -0x18) != &DAT_016128d0) {
      piVar13 = (int *)(local_90 + -8);
      do {
        iVar5 = *piVar13;
        cVar3 = '\x01';
        bVar4 = (bool)ExclusiveMonitorPass(piVar13,0x10);
        if (bVar4) {
          *piVar13 = iVar5 + -1;
          cVar3 = ExclusiveMonitorsStatus();
        }
      } while (cVar3 != '\0');
      if (iVar5 < 1) {
        operator_delete((undefined8 *)(local_90 + -0x18));
      }
    }
    pAVar8 = (App *)GetApp();
    FUN_010edbf8(&local_a0,"defaultInventoryHeight",auStack_a8);
    puVar9 = (undefined4 *)App::GetVar(pAVar8,(string *)&local_a0);
    fVar14 = (float)GetScreenSizeYf();
    *puVar9 = 1;
    puVar9[4] = fVar14 * 0.7;
    if (*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
          **)(puVar9 + 10) !=
        (signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
         *)0x0) {
      boost::
      signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
      ::operator()(*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
                     **)(puVar9 + 10),(Variant *)puVar9);
    }
    if ((undefined8 *)(local_a0 + -0x18) != &DAT_016128d0) {
      piVar13 = (int *)(local_a0 + -8);
      do {
        iVar5 = *piVar13;
        cVar3 = '\x01';
        bVar4 = (bool)ExclusiveMonitorPass(piVar13,0x10);
        if (bVar4) {
          *piVar13 = iVar5 + -1;
          cVar3 = ExclusiveMonitorsStatus();
        }
      } while (cVar3 != '\0');
      if (iVar5 < 1) {
        operator_delete((undefined8 *)(local_a0 + -0x18));
      }
    }
    pAVar8 = (App *)GetApp();
    FUN_010edbf8(&local_b0,"defaultLogHeight",auStack_b8);
    puVar9 = (undefined4 *)App::GetVar(pAVar8,(string *)&local_b0);
    fVar14 = (float)GetScreenSizeYf();
    *puVar9 = 1;
    puVar9[4] = fVar14 * 0.7;
    if (*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
          **)(puVar9 + 10) !=
        (signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
         *)0x0) {
      boost::
      signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
      ::operator()(*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
                     **)(puVar9 + 10),(Variant *)puVar9);
    }
    if ((undefined8 *)(local_b0 + -0x18) != &DAT_016128d0) {
      piVar13 = (int *)(local_b0 + -8);
      do {
        iVar5 = *piVar13;
        cVar3 = '\x01';
        bVar4 = (bool)ExclusiveMonitorPass(piVar13,0x10);
        if (bVar4) {
          *piVar13 = iVar5 + -1;
          cVar3 = ExclusiveMonitorsStatus();
        }
      } while (cVar3 != '\0');
                    /* try { // try from 009ab4d8 to 00aab4e3 has its CatchHandler @ 009ab608 */
      if (iVar5 < 1) {
        operator_delete((undefined8 *)(local_b0 + -0x18));
      }
    }
    fVar14 = (float)GetScreenSizeYf();
    DAT_015f8dfc = fVar14 * 0.7;
    _DAT_015f8e30 = (float)GetScreenSizeYf();
    _DAT_015f8e30 = _DAT_015f8e30 * 0.7;
  }
  this = (GameLogicComponent *)GetGameLogic();
  GameLogicComponent::InitializeLevelTouchStuff(this);
  pEVar10 = operator_new(0x118);
  FUN_010edbf8(&local_c0,"GameMenu",auStack_c8);
  Entity::Entity(pEVar10,&local_c0);
  pEVar10 = (Entity *)Entity::AddEntity(param_1,pEVar10);
  if ((undefined8 *)(local_c0 + -0x18) != &DAT_016128d0) {
    piVar13 = (int *)(local_c0 + -8);
    do {
      iVar5 = *piVar13;
      cVar3 = '\x01';
      bVar4 = (bool)ExclusiveMonitorPass(piVar13,0x10);
      if (bVar4) {
        *piVar13 = iVar5 + -1;
        cVar3 = ExclusiveMonitorsStatus();
      }
    } while (cVar3 != '\0');
    if (iVar5 < 1) {
      operator_delete((undefined8 *)(local_c0 + -0x18));
    }
  }
  CreateInputChatBar();
  LogMsg("Game menu created");
                    /* try { // try from 009ab0c8 to 00aab12f has its CatchHandler @ 009ab0c8
  this_00 = operator_new(0xb0);
  CustomInputComponent::CustomInputComponent(this_00);
  lVar11 = Entity::AddComponent(pEVar10,(EntityComponent *)this_00);
  FUN_010edbf8(&local_d0,"OnActivated",auStack_d8);
  uVar12 = VariantDB::GetFunction((VariantDB *)(lVar11 + 0x30),(string *)&local_d0);
  boost::slot<boost::function<void(VariantList*)>>::slot<void(VariantList*)>
            (asStack_108,OnPressingBackDuringGameplay);
                    /* try { // try from 009ab130 to 00aab143 has its CatchHandler @ 009ab4b0 */
  boost::
  signal1<void,VariantList*,boost::last_value<void>,int,std::less<int>,boost::function<void(VariantList*)>>
  ::connect(acStack_70,uVar12,asStack_108,0);
  boost::signals::connection::~connection(acStack_70);
  if (local_f8 != 0) {
                    /* try { // try from 009ab148 to 00aab167 has its CatchHandler @ 009ab418 */
    if (((local_f8 & 1) == 0) && (*(code **)(local_f8 & 0xfffffffffffffffe) != (code *)0x0)) {
      (**(code **)(local_f8 & 0xfffffffffffffffe))(auStack_f0,auStack_f0,2);
    }
                    /* try { // try from 009ab168 to 00aab1af has its CatchHandler @ 009ab0c8 */
    local_f8 = 0;
  }
  if (local_100 != (long *)0x0) {
    plVar1 = local_100 + 1;
    do {
      iVar5 = (int)*plVar1 + -1;
      cVar3 = '\x01';
      bVar4 = (bool)ExclusiveMonitorPass(plVar1,0x10);
      if (bVar4) {
        *(int *)plVar1 = iVar5;
        cVar3 = ExclusiveMonitorsStatus();
      }
    } while (cVar3 != '\0');
    if (iVar5 == 0) {
      (**(code **)(*local_100 + 0x10))(local_100);
      piVar13 = (int *)((long)local_100 + 0xc);
      do {
        iVar5 = *piVar13;
        cVar3 = '\x01';
        bVar4 = (bool)ExclusiveMonitorPass(piVar13,0x10);
        if (bVar4) {
          *piVar13 = iVar5 + -1;
          cVar3 = ExclusiveMonitorsStatus();
        }
      } while (cVar3 != '\0');
                    /* try { // try from 009ab1b0 to 00aab1c7 has its CatchHandler @ 009ab4b4 */
      if (iVar5 + -1 == 0) {
        (**(code **)(*local_100 + 0x18))(local_100);
      }
    }
  }
  if ((undefined8 *)(local_d0 + -0x18) != &DAT_016128d0) {
    piVar13 = (int *)(local_d0 + -8);
    do {
                    /* try { // try from 009ab320 to 00aab34f has its CatchHandler @ 009ab5ec */
      iVar5 = *piVar13;
      cVar3 = '\x01';
      bVar4 = (bool)ExclusiveMonitorPass(piVar13,0x10);
      if (bVar4) {
        *piVar13 = iVar5 + -1;
        cVar3 = ExclusiveMonitorsStatus();
      }
    } while (cVar3 != '\0');
    if (iVar5 < 1) {
      operator_delete((undefined8 *)(local_d0 + -0x18));
    }
  }
  FUN_010edbf8(&local_110,"keycode",auStack_118);
                    /* try { // try from 009ab1f0 to 00aab1fb has its CatchHandler @ 009ab5f0 */
  puVar9 = (undefined4 *)VariantDB::GetVar((VariantDB *)(lVar11 + 0x30),(string *)&local_110);
  *puVar9 = 5;
  puVar9[4] = 500000;
  if (*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
        **)(puVar9 + 10) !=
      (signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
       *)0x0) {
    boost::
    signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
    ::operator()(*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
                   **)(puVar9 + 10),(Variant *)puVar9);
  }
                    /* try { // try from 009ab228 to 00aab257 has its CatchHandler @ 009ab5e8 */
  if ((undefined8 *)(local_110 + -0x18) != &DAT_016128d0) {
    piVar13 = (int *)(local_110 + -8);
    do {
      iVar5 = *piVar13;
      cVar3 = '\x01';
      bVar4 = (bool)ExclusiveMonitorPass(piVar13,0x10);
      if (bVar4) {
        *piVar13 = iVar5 + -1;
        cVar3 = ExclusiveMonitorsStatus();
      }
                    /* try { // try from 009ab350 to 00aab4d7 has its CatchHandler @ 009ab0c8 */
    } while (cVar3 != '\0');
    if (iVar5 < 1) {
      operator_delete((undefined8 *)(local_110 + -0x18));
    }
  }
  InventoryMenuCreate(pEVar10);
  uVar7 = IsDesktop();
  if ((uVar7 & 1) != 0) {
    pAVar8 = (App *)GetApp();
    FUN_010edbf8(&local_120,"touch",auStack_128);
                    /* try { // try from 009ab260 to 00aab273 has its CatchHandler @ 009ab548 */
    piVar13 = (int *)App::GetVar(pAVar8,(string *)&local_120);
    if (*piVar13 == 0) {
                    /* try { // try from 009ab278 to 00aab2a7 has its CatchHandler @ 009ab458 */
      *piVar13 = 5;
      piVar13[4] = 0;
      if (*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
            **)(piVar13 + 10) !=
          (signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
           *)0x0) {
        boost::
        signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
        ::operator()(*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
                       **)(piVar13 + 10),(Variant *)piVar13);
      }
    }
    iVar5 = piVar13[4];
                    /* try { // try from 009ab2a8 to 00aab2bf has its CatchHandler @ 009ab554 */
    if ((undefined8 *)(local_120 + -0x18) != &DAT_016128d0) {
      piVar13 = (int *)(local_120 + -8);
      do {
        iVar2 = *piVar13;
        cVar3 = '\x01';
        bVar4 = (bool)ExclusiveMonitorPass(piVar13,0x10);
        if (bVar4) {
          *piVar13 = iVar2 + -1;
          cVar3 = ExclusiveMonitorsStatus();
        }
      } while (cVar3 != '\0');
      if (iVar2 < 1) {
        operator_delete((undefined8 *)(local_120 + -0x18));
      }
    }
    if (iVar5 == 0) goto LAB_009ab2b8;
  }
  AddTouchControls(pEVar10);
LAB_009ab2b8:
  AddMainMenuControls(pEVar10);
  if (lVar6 == local_58) {
                    /* try { // try from 009ab2e8 to 00aab2f3 has its CatchHandler @ 009ab5f4 */
    return pEVar10;
  }
  __stack_chk_fail();
}