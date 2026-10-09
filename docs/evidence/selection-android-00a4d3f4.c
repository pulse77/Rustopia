
/* WARNING: Removing unreachable block (ram,0x00a4dbfc) */
/* WARNING: Removing unreachable block (ram,0x00a4dbbc) */
/* WARNING: Removing unreachable block (ram,0x00a4dc40) */
/* WARNING: Removing unreachable block (ram,0x00a4dca0) */
/* WARNING: Removing unreachable block (ram,0x00a4db5c) */
/* WARNING: Removing unreachable block (ram,0x00a4d950) */
/* WARNING: Removing unreachable block (ram,0x00a4dab0) */
/* WARNING: Removing unreachable block (ram,0x00a4db7c) */
/* WARNING: Removing unreachable block (ram,0x00a4dc60) */
/* WARNING: Removing unreachable block (ram,0x00a4dc80) */
/* WARNING: Removing unreachable block (ram,0x00a4db9c) */
/* WARNING: Removing unreachable block (ram,0x00a4dbdc) */
/* WARNING: Removing unreachable block (ram,0x00a4da00) */
/* WARNING: Removing unreachable block (ram,0x00a4db3c) */
/* WARNING: Removing unreachable block (ram,0x00a4dce4) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* WorldSelectMenuOnSelect(VariantList*) */

void WorldSelectMenuOnSelect(VariantList *param_1)

{
  int iVar1;
  char cVar2;
  bool bVar3;
  long lVar4;
  int iVar5;
  undefined4 uVar6;
  uint uVar7;
  Entity *pEVar8;
  long lVar9;
  undefined8 uVar10;
  undefined8 *puVar11;
  MessageManager *pMVar12;
  GameLogicComponent *pGVar13;
  int *piVar14;
  long lVar15;
  long local_138;
  undefined1 auStack_130 [8];
  long local_128;
  long local_120;
  undefined1 auStack_118 [8];
  long local_110;
  undefined1 auStack_108 [8];
  long local_100;
  long local_f8;
  undefined1 auStack_f0 [8];
  long local_e8;
  undefined1 auStack_e0 [8];
  long local_d8;
  undefined1 auStack_d0 [8];
  long local_c8;
  undefined1 auStack_c0 [8];
  long local_b8;
  undefined1 auStack_b0 [8];
  long local_a8;
  long local_a0;
  long local_98;
  undefined1 auStack_90 [8];
  long local_88;
  undefined1 auStack_80 [8];
  long local_78;
  undefined1 auStack_70 [8];
  long local_68;
  long local_60;
  long local_58 [2];
  long local_48;

  lVar4 = ___stack_chk_guard;
                    /* try { // try from 00a4d3fc to 00b4d407 has its CatchHandler @ 00a4d514 */
  local_48 = ___stack_chk_guard;
                    /* try { // try from 00a4d428 to 00b4d437 has its CatchHandler @ 00a4d4fc */
  if (*(int *)(param_1 + 0x30) == 0) {
                    /* try { // try from 00a4d438 to 00b4d51f has its CatchHandler @ 00a4d388 */
    *(undefined4 *)(param_1 + 0x30) = 6;
    *(undefined8 *)(param_1 + 0x38) = 0;
    if (*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
          **)(param_1 + 0x58) !=
        (signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
         *)0x0) {
      boost::
      signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
      ::operator()(*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
                     **)(param_1 + 0x58),param_1 + 0x30);
    }
  }
  lVar15 = *(long *)(param_1 + 0x38);
  iVar5 = GetEntityRoot();
  Entity::PrintTreeAsText(iVar5);
  lVar9 = lVar15 + 0x48;
  FUN_010f1568(local_58,lVar9);
  iVar5 = FUN_010efa20(local_58,"Start");
  if ((undefined8 *)(local_58[0] + -0x18) != &DAT_016128d0) {
    piVar14 = (int *)(local_58[0] + -8);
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
      operator_delete((undefined8 *)(local_58[0] + -0x18));
    }
  }
  if (iVar5 == 0) {
    pEVar8 = (Entity *)GetEntityRoot();
    FUN_010edbf8(&local_68,"name_input_box",auStack_70);
    pEVar8 = (Entity *)Entity::GetEntityByName(pEVar8,(string *)&local_68);
    FUN_010edbf8(&local_78,"InputTextRender",auStack_80);
    lVar9 = Entity::GetComponentByName(pEVar8,(string *)&local_78,false);
    FUN_010edbf8(&local_88,"text",auStack_90);
    lVar9 = VariantDB::GetVar((VariantDB *)(lVar9 + 0x30),(string *)&local_88);
                    /* try { // try from 00a4d64c to 00b4d657 has its CatchHandler @ 00a4d6d8 */
    FUN_010f1568(&local_60,lVar9 + 0x20);
                    /* try { // try from 00a4d658 to 00b4d6db has its CatchHandler @ 00a4d520 */
    if ((undefined8 *)(local_88 + -0x18) != &DAT_016128d0) {
      piVar14 = (int *)(local_88 + -8);
      do {
        iVar5 = *piVar14;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar14,0x10);
        if (bVar3) {
          *piVar14 = iVar5 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar5 < 1) {
        operator_delete((undefined8 *)(local_88 + -0x18));
      }
    }
    if ((undefined8 *)(local_78 + -0x18) != &DAT_016128d0) {
      piVar14 = (int *)(local_78 + -8);
      do {
        iVar5 = *piVar14;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar14,0x10);
        if (bVar3) {
          *piVar14 = iVar5 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar5 < 1) {
        operator_delete((undefined8 *)(local_78 + -0x18));
      }
    }
    if ((undefined8 *)(local_68 + -0x18) != &DAT_016128d0) {
      piVar14 = (int *)(local_68 + -8);
      do {
        iVar5 = *piVar14;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar14,0x10);
        if (bVar3) {
          *piVar14 = iVar5 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar5 < 1) {
        operator_delete((undefined8 *)(local_68 + -0x18));
      }
    }
    FUN_010f1568(&local_98,&local_60);
    WorldSelectLaunch(lVar15,&local_98);
    if ((undefined8 *)(local_98 + -0x18) != &DAT_016128d0) {
      piVar14 = (int *)(local_98 + -8);
      do {
        iVar5 = *piVar14;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar14,0x10);
        if (bVar3) {
          *piVar14 = iVar5 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar5 < 1) {
        operator_delete((undefined8 *)(local_98 + -0x18));
      }
    }
                    /* catch() { ... } // from try @ 00a4d5b4 with catch @ 00a4d6b4 */
    puVar11 = (undefined8 *)(local_60 + -0x18);
    if (puVar11 == &DAT_016128d0) goto LAB_00a4d8e4;
    piVar14 = (int *)(local_60 + -8);
                    /* catch() { ... } // from try @ 00a4d58c with catch @ 00a4d6cc */
    do {
      iVar5 = *piVar14;
                    /* catch() { ... } // from try @ 00a4d64c with catch @ 00a4d6d8 */
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar14,0x10);
      if (bVar3) {
        *piVar14 = iVar5 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
  }
  else {
    FUN_010f1568(&local_a0,lVar9);
    iVar5 = FUN_010efa20(&local_a0,"Back");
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
    if (iVar5 == 0) {
      DisableAllButtonsEntity(*(Entity **)(lVar15 + 0xd8),true);
      SlideScreen(*(Entity **)(lVar15 + 0xd8),false,500,0);
                    /* try { // try from 00a4d704 to 00b4d70b has its CatchHandler @ 00a4d72c */
      FUN_010edbf8(&local_a8,"WorldSelectDeleting",auStack_b0);
      Entity::SetName(lVar15,&local_a8);
                    /* catch(type#1 @ 00000000) { ... } // from try @ 00a4d704 with catch @ 00a4d72c
                        */
      if ((undefined8 *)(local_a8 + -0x18) != &DAT_016128d0) {
        piVar14 = (int *)(local_a8 + -8);
        do {
          iVar5 = *piVar14;
          cVar2 = '\x01';
          bVar3 = (bool)ExclusiveMonitorPass(piVar14,0x10);
          if (bVar3) {
            *piVar14 = iVar5 + -1;
            cVar2 = ExclusiveMonitorsStatus();
          }
        } while (cVar2 != '\0');
        if (iVar5 < 1) {
          operator_delete((undefined8 *)(local_a8 + -0x18));
        }
      }
      pMVar12 = (MessageManager *)GetMessageManager();
      uVar10 = *(undefined8 *)(lVar15 + 0xd8);
      FUN_010edbf8(&local_b8,&LAB_01114be8,auStack_c0);
      uVar6 = GetTiming();
      MessageManager::CallEntityFunction(pMVar12,uVar10,500,&local_b8,0,uVar6);
      if ((undefined8 *)(local_b8 + -0x18) != &DAT_016128d0) {
        piVar14 = (int *)(local_b8 + -8);
        do {
          iVar5 = *piVar14;
          cVar2 = '\x01';
          bVar3 = (bool)ExclusiveMonitorPass(piVar14,0x10);
          if (bVar3) {
            *piVar14 = iVar5 + -1;
            cVar2 = ExclusiveMonitorsStatus();
          }
        } while (cVar2 != '\0');
        if (iVar5 < 1) {
          operator_delete((undefined8 *)(local_b8 + -0x18));
        }
      }
      lVar9 = GetApp();
      ENetClient::Kill(*(ENetClient **)(lVar9 + 0xe88));
      KillLog();
      pGVar13 = (GameLogicComponent *)GetGameLogic();
      GameLogicComponent::ClearPaw2018SkinColorAbilities(pGVar13);
      pGVar13 = (GameLogicComponent *)GetGameLogic();
      GameLogicComponent::KillWorld(pGVar13,false);
      pGVar13 = (GameLogicComponent *)GetGameLogic();
      GameLogicComponent::KillLevelTouchStuff(pGVar13);
      pEVar8 = (Entity *)GetEntityRoot();
      FUN_010edbf8(&local_c8,"GUI",auStack_d0);
      pEVar8 = (Entity *)Entity::GetEntityByName(pEVar8,(string *)&local_c8);
      OnlineMenuCreate(pEVar8);
      if ((undefined8 *)(local_c8 + -0x18) != &DAT_016128d0) {
        piVar14 = (int *)(local_c8 + -8);
        do {
          iVar5 = *piVar14;
          cVar2 = '\x01';
          bVar3 = (bool)ExclusiveMonitorPass(piVar14,0x10);
          if (bVar3) {
            *piVar14 = iVar5 + -1;
            cVar2 = ExclusiveMonitorsStatus();
          }
        } while (cVar2 != '\0');
        if (iVar5 < 1) {
          operator_delete((undefined8 *)(local_c8 + -0x18));
        }
      }
      pMVar12 = (MessageManager *)GetMessageManager();
      FUN_010edbf8(&local_d8,"audio/mp3/theme.mp3",auStack_e0);
      MessageManager::SendGame(pMVar12,0x31,&local_d8,200,1);
      puVar11 = (undefined8 *)(local_d8 + -0x18);
      if (puVar11 == &DAT_016128d0) goto LAB_00a4d8e4;
      piVar14 = (int *)(local_d8 + -8);
      do {
        iVar5 = *piVar14;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar14,0x10);
        if (bVar3) {
          *piVar14 = iVar5 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
    }
    else {
      pEVar8 = (Entity *)GetEntityRoot();
      FUN_010edbf8(&local_e8,"name_input_box",auStack_f0);
      pEVar8 = (Entity *)Entity::GetEntityByName(pEVar8,(string *)&local_e8);
                    /* catch() { ... } // from try @ 00a4d428 with catch @ 00a4d4fc */
      if ((undefined8 *)(local_e8 + -0x18) != &DAT_016128d0) {
        piVar14 = (int *)(local_e8 + -8);
        do {
          iVar5 = *piVar14;
          cVar2 = '\x01';
          bVar3 = (bool)ExclusiveMonitorPass(piVar14,0x10);
          if (bVar3) {
            *piVar14 = iVar5 + -1;
            cVar2 = ExclusiveMonitorsStatus();
          }
        } while (cVar2 != '\0');
        if (iVar5 < 1) {
          operator_delete((undefined8 *)(local_e8 + -0x18));
        }
      }
                    /* catch() { ... } // from try @ 00a4d3fc with catch @ 00a4d514 */
      FUN_010f1568(&local_f8,lVar9);
                    /* catch() { ... } // from try @ 00a4d658 with catch @ 00a4d520 */
      FUN_010edbf8(&local_100,"button|",auStack_108);
      FUN_010edbf8(&local_110,"",auStack_118);
      StringReplace((string *)&local_100,(string *)&local_110,(string *)&local_f8);
      if ((undefined8 *)(local_110 + -0x18) != &DAT_016128d0) {
        piVar14 = (int *)(local_110 + -8);
        do {
          iVar5 = *piVar14;
          cVar2 = '\x01';
          bVar3 = (bool)ExclusiveMonitorPass(piVar14,0x10);
          if (bVar3) {
            *piVar14 = iVar5 + -1;
            cVar2 = ExclusiveMonitorsStatus();
          }
        } while (cVar2 != '\0');
        if (iVar5 < 1) {
          operator_delete((undefined8 *)(local_110 + -0x18));
        }
      }
      if ((undefined8 *)(local_100 + -0x18) != &DAT_016128d0) {
        piVar14 = (int *)(local_100 + -8);
        do {
          iVar5 = *piVar14;
          cVar2 = '\x01';
          bVar3 = (bool)ExclusiveMonitorPass(piVar14,0x10);
          if (bVar3) {
            *piVar14 = iVar5 + -1;
            cVar2 = ExclusiveMonitorsStatus();
          }
        } while (cVar2 != '\0');
        if (iVar5 < 1) {
          operator_delete((undefined8 *)(local_100 + -0x18));
        }
      }
      lVar9 = FUN_010eec5c(&local_f8,&DAT_01127140,0,1);
                    /* try { // try from 00a4d58c to 00b4d597 has its CatchHandler @ 00a4d6cc */
      if (lVar9 == -1) {
        SetTextEntity(pEVar8,(string *)&local_f8);
        pEVar8 = (Entity *)GetEntityRoot();
        FUN_010edbf8(&local_128,"Start",auStack_130);
        pEVar8 = (Entity *)Entity::GetEntityByName(pEVar8,(string *)&local_128);
        if ((undefined8 *)(local_128 + -0x18) != &DAT_016128d0) {
          piVar14 = (int *)(local_128 + -8);
          do {
            iVar5 = *piVar14;
            cVar2 = '\x01';
            bVar3 = (bool)ExclusiveMonitorPass(piVar14,0x10);
            if (bVar3) {
              *piVar14 = iVar5 + -1;
              cVar2 = ExclusiveMonitorsStatus();
            }
          } while (cVar2 != '\0');
          if (iVar5 < 1) {
            operator_delete((undefined8 *)(local_128 + -0x18));
          }
        }
        uVar7 = IsDisabledEntity(pEVar8);
        if ((uVar7 & 1) == 0) {
          FUN_010f1568(&local_138,&local_f8);
          WorldSelectLaunch(lVar15,&local_138);
          puVar11 = (undefined8 *)(local_138 + -0x18);
          if (puVar11 != &DAT_016128d0) {
            piVar14 = (int *)(local_138 + -8);
            do {
              iVar5 = *piVar14;
              cVar2 = '\x01';
              bVar3 = (bool)ExclusiveMonitorPass(piVar14,0x10);
              if (bVar3) {
                *piVar14 = iVar5 + -1;
                cVar2 = ExclusiveMonitorsStatus();
              }
            } while (cVar2 != '\0');
            goto LAB_00a4dcf0;
          }
        }
      }
      else {
        uVar10 = FUN_010f1568(&local_120,&local_f8);
        WorldButtonLaunch(uVar10,&local_120);
        puVar11 = (undefined8 *)(local_120 + -0x18);
        if (puVar11 != &DAT_016128d0) {
                    /* try { // try from 00a4d5b4 to 00b4d5bb has its CatchHandler @ 00a4d6b4 */
          piVar14 = (int *)(local_120 + -8);
          do {
            iVar5 = *piVar14;
            cVar2 = '\x01';
            bVar3 = (bool)ExclusiveMonitorPass(piVar14,0x10);
            if (bVar3) {
              *piVar14 = iVar5 + -1;
              cVar2 = ExclusiveMonitorsStatus();
            }
          } while (cVar2 != '\0');
LAB_00a4dcf0:
          if (iVar5 < 1) {
            operator_delete(puVar11);
          }
        }
      }
      puVar11 = (undefined8 *)(local_f8 + -0x18);
      if (puVar11 == &DAT_016128d0) goto LAB_00a4d8e4;
      piVar14 = (int *)(local_f8 + -8);
      do {
        iVar5 = *piVar14;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar14,0x10);
        if (bVar3) {
          *piVar14 = iVar5 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
    }
  }
  if (iVar5 < 1) {
    operator_delete(puVar11);
  }
LAB_00a4d8e4:
  if (lVar4 != local_48) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
  return;
}
