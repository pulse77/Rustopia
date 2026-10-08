
/* WARNING: Removing unreachable block (ram,0x00a392a4) */
/* WARNING: Removing unreachable block (ram,0x00a39284) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* OnlineMenuOnConnect(Entity*) */

void OnlineMenuOnConnect(Entity *param_1)

{
  int iVar1;
  char cVar2;
  bool bVar3;
  long lVar4;
  undefined4 uVar5;
  MessageManager *pMVar6;
  long lVar7;
  int *piVar8;
  Entity *pEVar9;
  undefined1 auStack_60 [8];
  long local_58;
  undefined1 auStack_50 [8];
  long local_48 [2];
  long local_38;

  lVar4 = ___stack_chk_guard;
                    /* catch() { ... } // from try @ 00a38bf8 with catch @ 00a390fc
                       catch() { ... } // from try @ 00a38ddc with catch @ 00a390fc */
  local_38 = ___stack_chk_guard;
  if (param_1 == (Entity *)0x0) {
    lVar7 = GetBaseApp();
                    /* catch() { ... } // from try @ 00a38b98 with catch @ 00a3912c */
                    /* catch() { ... } // from try @ 00a38ba8 with catch @ 00a39134 */
    FUN_010edbf8(local_48,"OnlineMenu",auStack_50);
    pEVar9 = (Entity *)Entity::GetEntityByName((Entity *)(lVar7 + 0x958),(string *)local_48);
    if ((undefined8 *)(local_48[0] + -0x18) != &DAT_016128d0) {
      piVar8 = (int *)(local_48[0] + -8);
      do {
        iVar1 = *piVar8;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar8,0x10);
        if (bVar3) {
          *piVar8 = iVar1 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar1 < 1) {
        operator_delete((undefined8 *)(local_48[0] + -0x18));
      }
    }
  }
  else {
    pEVar9 = *(Entity **)(param_1 + 0xd8);
  }
  if (pEVar9 == (Entity *)0x0) {
    LogUtil("ERROR","OnlineMenuOnConnect",0x71,"%s","pOnlineMenu != nullptr");
  }
  else {
    DisableAllButtonsEntity(pEVar9,true);
    OnlineSaveSettings();
                    /* catch() { ... } // from try @ 00a38bdc with catch @ 00a39184 */
    SlideScreen(pEVar9,false,500,0);
                    /* catch() { ... } // from try @ 00a38bf0 with catch @ 00a3918c */
    pMVar6 = (MessageManager *)GetMessageManager();
    FUN_010edbf8(&local_58,&LAB_01114be8,auStack_60);
    uVar5 = GetTiming();
    MessageManager::CallEntityFunction(pMVar6,pEVar9,500,&local_58,0,uVar5);
    if ((undefined8 *)(local_58 + -0x18) != &DAT_016128d0) {
      piVar8 = (int *)(local_58 + -8);
      do {
        iVar1 = *piVar8;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar8,0x10);
        if (bVar3) {
          *piVar8 = iVar1 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar1 < 1) {
        operator_delete((undefined8 *)(local_58 + -0x18));
      }
    }
    lVar7 = GetApp();
    *(undefined1 *)(*(long *)(lVar7 + 0xe88) + 0x10c) = 0;
    InitConnection();
  }
  if (lVar4 != local_38) {
                    /* WARNING: Subroutine does not return */
                    /* catch() { ... } // from try @ 00a38e88 with catch @ 00a39304 */
    __stack_chk_fail();
  }
  return;
}
