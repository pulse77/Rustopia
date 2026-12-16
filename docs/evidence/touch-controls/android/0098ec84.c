/* GameLogicComponent::InitializeLevelTouchStuff() */
void __thiscall GameLogicComponent::InitializeLevelTouchStuff(GameLogicComponent *this)
{
  int iVar1;
  char cVar2;
  bool bVar3;
  long lVar4;
  long lVar5;
  TouchHandlerArcadeComponent *this_00;
  undefined4 *puVar6;
  LevelTouchComponent *this_01;
  int *piVar7;
  Entity *pEVar8;
  undefined1 auStack_80 [8];
  long local_78;
  undefined1 auStack_70 [8];
  long local_68;
  undefined1 auStack_60 [8];
  long local_58 [2];
  long local_48;
  lVar4 = ___stack_chk_guard;
  local_48 = ___stack_chk_guard;
  pEVar8 = *(Entity **)(this + 0x28);
  FUN_010edbf8(local_58,"TouchHandlerArcade",auStack_60);
  lVar5 = Entity::GetComponentByName(pEVar8,(string *)local_58,false);
  if ((undefined8 *)(local_58[0] + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_58[0] + -8);
    do {
      iVar1 = *piVar7;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar3) {
        *piVar7 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_58[0] + -0x18));
    }
  }
  if (lVar5 == 0) {
    pEVar8 = *(Entity **)(this + 0x28);
    this_00 = operator_new(0x108);
    TouchHandlerArcadeComponent::TouchHandlerArcadeComponent(this_00);
    lVar5 = Entity::AddComponent(pEVar8,(EntityComponent *)this_00);
    FUN_010edbf8(&local_68,"dontClaimOwnerShip",auStack_70);
    puVar6 = (undefined4 *)VariantDB::GetVar((VariantDB *)(lVar5 + 0x30),(string *)&local_68);
    *puVar6 = 5;
    puVar6[4] = 1;
    if (*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
          **)(puVar6 + 10) !=
        (signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
         *)0x0) {
      boost::
      signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
      ::operator()(*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
                     **)(puVar6 + 10),(Variant *)puVar6);
    }
    if ((undefined8 *)(local_68 + -0x18) != &DAT_016128d0) {
      piVar7 = (int *)(local_68 + -8);
                    /* try { // try from 0098ee88 to 00a8eecf has its CatchHandler @ 0098ee88
      do {
        iVar1 = *piVar7;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
        if (bVar3) {
          *piVar7 = iVar1 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar1 < 1) {
        operator_delete((undefined8 *)(local_68 + -0x18));
      }
    }
  }
  pEVar8 = *(Entity **)(this + 0x28);
                    /* try { // try from 0098ed80 to 00a8ed8f has its CatchHandler @ 0098ee6c */
  FUN_010edbf8(&local_78,"LevelTouch",auStack_80);
                    /* try { // try from 0098ed94 to 00a8edb7 has its CatchHandler @ 0098ee20 */
  lVar5 = Entity::GetComponentByName(pEVar8,(string *)&local_78,false);
  if ((undefined8 *)(local_78 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_78 + -8);
    do {
      iVar1 = *piVar7;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar3) {
        *piVar7 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_78 + -0x18));
    }
  }
  if (lVar5 == 0) {
    pEVar8 = *(Entity **)(this + 0x28);
                    /* try { // try from 0098edb8 to 00a8ee87 has its CatchHandler @ 0098ecd4 */
    this_01 = operator_new(200);
    LevelTouchComponent::LevelTouchComponent(this_01);
    Entity::AddComponent(pEVar8,(EntityComponent *)this_01);
  }
  if (lVar4 != local_48) {
    __stack_chk_fail();
  }
  return;
}