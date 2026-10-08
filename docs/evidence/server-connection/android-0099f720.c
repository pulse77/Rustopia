
/* WARNING: Removing unreachable block (ram,0x0099f9d4) */
/* WARNING: Removing unreachable block (ram,0x0099f970) */
/* WARNING: Removing unreachable block (ram,0x0099f950) */
/* WARNING: Removing unreachable block (ram,0x0099f990) */
/* WARNING: Removing unreachable block (ram,0x0099f9f4) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* ConnectMenuOnSelect(VariantList*) */

void ConnectMenuOnSelect(VariantList *param_1)

{
  int iVar1;
  char cVar2;
  bool bVar3;
  long lVar4;
  long lVar5;
  int iVar6;
  GameLogicComponent *pGVar7;
  Entity *pEVar8;
  int *piVar9;
  long lVar10;
  long local_70;
  undefined1 auStack_68 [8];
  long local_60;
  long local_58;
  long local_50;
  long local_48 [2];
  long local_38;

  lVar4 = ___stack_chk_guard;
  local_38 = ___stack_chk_guard;
  if (*(int *)(param_1 + 0x30) == 0) {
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
  lVar10 = *(long *)(param_1 + 0x38);
  iVar6 = GetEntityRoot();
                    /* try { // try from 0099f778 to 00a9f7af has its CatchHandler @ 0099f778
                       catch() { ... } // from try @ 0099f778 with catch @ 0099f778
                       catch() { ... } // from try @ 0099f7c0 with catch @ 0099f778 */
  Entity::PrintTreeAsText(iVar6);
  lVar10 = lVar10 + 0x48;
  FUN_010f1568(local_48,lVar10);
  lVar5 = local_48[0];
  Variant::Print();
  LogMsg("Clicked %s entity at %s",lVar5,local_50);
                    /* try { // try from 0099f7b0 to 00a9f7bf has its CatchHandler @ 0099f83c */
                    /* try { // try from 0099f7c0 to 00a9f8a3 has its CatchHandler @ 0099f778 */
  if ((undefined8 *)(local_50 + -0x18) != &DAT_016128d0) {
    piVar9 = (int *)(local_50 + -8);
    do {
      iVar6 = *piVar9;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
      if (bVar3) {
        *piVar9 = iVar6 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar6 < 1) {
      operator_delete((undefined8 *)(local_50 + -0x18));
    }
  }
  if ((undefined8 *)(local_48[0] + -0x18) != &DAT_016128d0) {
    piVar9 = (int *)(local_48[0] + -8);
    do {
      iVar6 = *piVar9;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
      if (bVar3) {
        *piVar9 = iVar6 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar6 < 1) {
      operator_delete((undefined8 *)(local_48[0] + -0x18));
    }
  }
  FUN_010f1568(&local_58,lVar10);
  iVar6 = FUN_010efa20(&local_58,"Cancel");
  if ((undefined8 *)(local_58 + -0x18) != &DAT_016128d0) {
    piVar9 = (int *)(local_58 + -8);
    do {
      iVar1 = *piVar9;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
      if (bVar3) {
        *piVar9 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_58 + -0x18));
    }
  }
  if (iVar6 == 0) {
    LogToConsole("Canceled logon.");
    lVar10 = GetApp();
    ENetClient::Kill(*(ENetClient **)(lVar10 + 0xe88));
    pGVar7 = (GameLogicComponent *)GetGameLogic();
    GameLogicComponent::KillWorld(pGVar7,false);
    pGVar7 = (GameLogicComponent *)GetGameLogic();
    GameLogicComponent::KillLevelTouchStuff(pGVar7);
    pEVar8 = (Entity *)GetEntityRoot();
    FUN_010edbf8(&local_60,"GUI",auStack_68);
    pEVar8 = (Entity *)Entity::GetEntityByName(pEVar8,(string *)&local_60);
    OnlineMenuCreate(pEVar8);
    if ((undefined8 *)(local_60 + -0x18) != &DAT_016128d0) {
      piVar9 = (int *)(local_60 + -8);
      do {
        iVar6 = *piVar9;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
        if (bVar3) {
          *piVar9 = iVar6 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar6 < 1) {
        operator_delete((undefined8 *)(local_60 + -0x18));
                    /* try { // try from 0099fa10 to 00a9fa1b has its CatchHandler @ 0099fc24 */
      }
    }
    KillLog();
    KillConnectMenu();
  }
  else {
    FUN_010f1568(&local_70,lVar10);
    LaunchURL(&local_70);
    if ((undefined8 *)(local_70 + -0x18) != &DAT_016128d0) {
      piVar9 = (int *)(local_70 + -8);
                    /* catch() { ... } // from try @ 0099f7b0 with catch @ 0099f83c */
      do {
        iVar6 = *piVar9;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
        if (bVar3) {
          *piVar9 = iVar6 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar6 < 1) {
                    /* try { // try from 0099f9ec to 00a9fa0f has its CatchHandler @ 0099f904 */
        operator_delete((undefined8 *)(local_70 + -0x18));
      }
    }
  }
  if (lVar4 != local_38) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
  return;
}
