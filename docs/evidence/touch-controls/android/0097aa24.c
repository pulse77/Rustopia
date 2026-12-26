/* GameLogicComponent::OnPinchMod(VariantList*) */
void __thiscall GameLogicComponent::OnPinchMod(GameLogicComponent *this,VariantList *param_1)
{
  int iVar1;
  char cVar2;
  bool bVar3;
  long lVar4;
  long lVar5;
  int *piVar6;
  float fVar7;
  float fVar8;
  undefined1 auStack_60 [8];
  long local_58 [2];
  long local_48;
  lVar4 = ___stack_chk_guard;
  local_48 = ___stack_chk_guard;
  if (*(int *)(param_1 + 0x30) == 0) {
    *(undefined4 *)(param_1 + 0x30) = 1;
    *(undefined4 *)(param_1 + 0x40) = 0;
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
  fVar8 = *(float *)(param_1 + 0x40);
  lVar5 = GetGameLogic();
  lVar5 = *(long *)(lVar5 + 0x28);
                    /* try { // try from 0097aa94 to 00a7aaa7 has its CatchHandler @ 0097ab44 */
  FUN_010edbf8(local_58,"scale2d",auStack_60);
  piVar6 = (int *)VariantDB::GetVar((VariantDB *)(lVar5 + 0x70),(string *)local_58);
                    /* try { // try from 0097aaa8 to 00a7aab7 has its CatchHandler @ 0097ab4c */
  if (*piVar6 == 0) {
                    /* try { // try from 0097aab8 to 00a7abaf has its CatchHandler @ 0097aa6c */
    *piVar6 = 3;
    piVar6[4] = 0;
    piVar6[5] = 0;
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
  fVar7 = (float)piVar6[4];
  if ((undefined8 *)(local_58[0] + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_58[0] + -8);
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
      operator_delete((undefined8 *)(local_58[0] + -0x18));
    }
  }
  ModExistingZoom(this,fVar8 * fVar7 * 3.0,true);
  if (lVar4 == local_48) {
    return;
  }
  __stack_chk_fail();
}