/* TouchHandlerArcadeComponent::HandleClickMove(CL_Vec2<float>&, unsigned int) */
void __thiscall
TouchHandlerArcadeComponent::HandleClickMove
          (TouchHandlerArcadeComponent *this,CL_Vec2 *param_1,uint param_2)
{
  int iVar1;
  char cVar2;
  bool bVar3;
  long lVar4;
  BaseApp *this_00;
  TouchTrackInfo *this_01;
  signal1<void,VariantList*,boost::last_value<void>,int,std::less<int>,boost::function<void(VariantList*)>>
  *psVar5;
  VariantList *this_02;
  undefined4 *puVar6;
  int *piVar7;
  long lVar8;
  float fVar9;
  float fVar10;
  undefined1 auStack_640 [8];
  long local_638;
  undefined1 auStack_630 [8];
  long local_628;
  undefined1 auStack_620 [8];
  long local_618;
  undefined1 auStack_610 [8];
  long local_608 [2];
  undefined4 local_5f8 [4];
  undefined4 local_5e8;
  undefined1 *local_5d8;
  undefined8 uStack_5d0;
  undefined4 local_5c8 [4];
  uint local_5b8;
  undefined1 *local_5a8;
  undefined8 uStack_5a0;
  undefined4 local_598 [2];
  undefined8 local_590;
  undefined1 *local_578;
  undefined8 uStack_570;
  undefined4 local_568 [4];
  float local_558;
  float fStack_554;
  undefined1 *local_548;
  undefined8 uStack_540;
  VariantList aVStack_538 [48];
  Variant aVStack_508 [48];
  Variant aVStack_4d8 [48];
  Variant aVStack_4a8 [48];
  Variant aVStack_478 [48];
  Variant aVStack_448 [48];
  undefined4 local_418 [4];
  undefined4 local_408;
  undefined1 *local_3f8;
  undefined8 local_3f0;
  undefined4 local_3e8 [4];
  uint local_3d8;
  undefined1 *local_3c8;
  undefined8 local_3c0;
  undefined4 local_3b8 [2];
  undefined8 local_3b0;
  undefined1 *local_398;
  undefined8 local_390;
  undefined4 local_388 [4];
  float local_378;
  undefined4 local_374;
  undefined1 *local_368;
  undefined8 local_360;
  VariantList aVStack_358 [48];
  Variant aVStack_328 [48];
  Variant aVStack_2f8 [48];
  Variant aVStack_2c8 [48];
  Variant aVStack_298 [48];
  Variant aVStack_268 [48];
  undefined4 local_238 [4];
  undefined4 local_228;
  undefined1 *local_218;
  undefined8 local_210;
  undefined4 local_208 [4];
  uint local_1f8;
  undefined1 *local_1e8;
  undefined8 local_1e0;
  undefined4 local_1d8 [2];
  undefined8 local_1d0;
  undefined1 *local_1b8;
  undefined8 local_1b0;
  undefined4 local_1a8 [4];
  undefined4 local_198;
  undefined4 local_194;
  undefined1 *local_188;
  undefined8 local_180;
  VariantList aVStack_178 [48];
  Variant aVStack_148 [48];
  Variant aVStack_118 [48];
  Variant aVStack_e8 [48];
  Variant aVStack_b8 [48];
  Variant aVStack_88 [48];
  long local_58;
  lVar4 = ___stack_chk_guard;
                    /* try { // try from 00904598 to 00a0459b has its CatchHandler @ 009045ac */
                    /* try { // try from 0090459c to 00a045af has its CatchHandler @ 0090413c */
  local_58 = ___stack_chk_guard;
  this_00 = (BaseApp *)GetBaseApp();
  this_01 = (TouchTrackInfo *)BaseApp::GetTouch(this_00,param_2);
  if (*(uint *)(this + 0xe0) == param_2) {
    fVar9 = *(float *)param_1;
                    /* try { // try from 00904604 to 00a04607 has its CatchHandler @ 00904618 */
    if (((*(float *)(this + 0xd0) <= fVar9) && (fVar9 <= *(float *)(this + 0xd8))) ||
       ((fVar9 <= *(float *)(this + 0xd0) && (*(float *)(this + 0xd8) <= fVar9)))) {
      fVar10 = *(float *)(param_1 + 4);
                        */
      if (((*(float *)(this + 0xd4) <= fVar10) && (fVar10 <= *(float *)(this + 0xdc))) ||
         ((fVar10 <= *(float *)(this + 0xd4) && (*(float *)(this + 0xdc) <= fVar10)))) {
        lVar8 = *(long *)(this + 0x28);
        FUN_010edbf8(local_608,"OnOverMove",auStack_610);
        psVar5 = (signal1<void,VariantList*,boost::last_value<void>,int,std::less<int>,boost::function<void(VariantList*)>>
                  *)VariantDB::GetFunctionIfExists((VariantDB *)(lVar8 + 0x70),(string *)local_608);
        if ((undefined8 *)(local_608[0] + -0x18) != &DAT_016128d0) {
          piVar7 = (int *)(local_608[0] + -8);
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
            operator_delete((undefined8 *)(local_608[0] + -0x18));
          }
        }
        if (psVar5 == (signal1<void,VariantList*,boost::last_value<void>,int,std::less<int>,boost::function<void(VariantList*)>>
                       *)0x0) goto LAB_00904828;
        local_218 = &DAT_016128e8;
        local_180 = 0;
        local_1a8[0] = 3;
        local_198 = *(undefined4 *)param_1;
        local_194 = *(undefined4 *)(param_1 + 4);
        local_1d0 = *(undefined8 *)(this + 0x28);
        local_1d8[0] = 6;
        local_1b0 = 0;
        local_1e0 = 0;
        local_208[0] = 5;
        local_210 = 0;
        local_238[0] = 5;
                    /* try { // try from 009048f0 to 00a048fb has its CatchHandler @ 00904fc4 */
        local_228 = 1;
                    /* try { // try from 00904908 to 00a0490f has its CatchHandler @ 00904fd0 */
        local_1f8 = param_2;
        local_1e8 = local_218;
        local_1b8 = local_218;
        local_188 = local_218;
        VariantList::VariantList(aVStack_178,local_1a8,local_1d8,local_208,local_238);
        Variant::~Variant((Variant *)local_238);
        Variant::~Variant((Variant *)local_208);
        Variant::~Variant((Variant *)local_1d8);
        Variant::~Variant((Variant *)local_1a8);
                    /* try { // try from 0090493c to 00a0494b has its CatchHandler @ 00904d90 */
        boost::
        signal1<void,VariantList*,boost::last_value<void>,int,std::less<int>,boost::function<void(VariantList*)>>
        ::operator()(psVar5,aVStack_178);
        Variant::~Variant(aVStack_88);
                    /* try { // try from 0090494c to 00a0494f has its CatchHandler @ 0090502c */
        Variant::~Variant(aVStack_b8);
        Variant::~Variant(aVStack_e8);
        Variant::~Variant(aVStack_118);
        Variant::~Variant(aVStack_148);
        this_02 = aVStack_178;
        goto LAB_00904824;
      }
    }
    puVar6 = *(undefined4 **)(this + 0x98);
    *puVar6 = 5;
    puVar6[4] = 0;
    if (*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
          **)(puVar6 + 10) !=
        (signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
         *)0x0) {
                    /* try { // try from 00904650 to 00a04663 has its CatchHandler @ 00904668 */
      boost::
      signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
      ::operator()(*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
                     **)(puVar6 + 10),(Variant *)puVar6);
      fVar9 = *(float *)param_1;
    }
                    /* try { // try from 00904700 to 00a04713 has its CatchHandler @ 00904e6c */
    local_360 = 0;
    local_388[0] = 3;
    local_3f8 = &DAT_016128e8;
    local_374 = *(undefined4 *)(param_1 + 4);
                    /* try { // try from 00904718 to 00a0471b has its CatchHandler @ 00904ef4 */
    local_3b0 = *(undefined8 *)(this + 0x28);
    local_390 = 0;
    local_3b8[0] = 6;
                    /* try { // try from 00904734 to 00a0476b has its CatchHandler @ 00904d90 */
    local_3c0 = 0;
    local_3e8[0] = 5;
    local_3f0 = 0;
    local_418[0] = 5;
    local_408 = 0;
    local_3d8 = param_2;
    local_3c8 = local_3f8;
    local_398 = local_3f8;
    local_378 = fVar9;
    local_368 = local_3f8;
    VariantList::VariantList(aVStack_358,local_388,local_3b8,local_3e8,local_418);
                    /* try { // try from 0090476c to 00a0477f has its CatchHandler @ 00904f7c */
    Variant::~Variant((Variant *)local_418);
    Variant::~Variant((Variant *)local_3e8);
                    /* try { // try from 00904780 to 00a0478f has its CatchHandler @ 00904fb8 */
    Variant::~Variant((Variant *)local_3b8);
    Variant::~Variant((Variant *)local_388);
    lVar8 = *(long *)(this + 0x28);
    FUN_010edbf8(&local_618,"OnOverEnd",auStack_620);
    psVar5 = (signal1<void,VariantList*,boost::last_value<void>,int,std::less<int>,boost::function<void(VariantList*)>>
              *)VariantDB::GetFunction((VariantDB *)(lVar8 + 0x70),(string *)&local_618);
                    /* try { // try from 009047b4 to 00a047bf has its CatchHandler @ 00904fc4 */
    boost::
    signal1<void,VariantList*,boost::last_value<void>,int,std::less<int>,boost::function<void(VariantList*)>>
    ::operator()(psVar5,aVStack_358);
                    /* try { // try from 009047c4 to 00a047cf has its CatchHandler @ 00904de8 */
    if ((undefined8 *)(local_618 + -0x18) != &DAT_016128d0) {
      piVar7 = (int *)(local_618 + -8);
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
        operator_delete((undefined8 *)(local_618 + -0x18));
      }
    }
    *(undefined8 *)(this + 0xe0) = 0xffffffffffffffff;
    EndPinchIfNeeded(this);
    if (**(int **)(this + 200) == 0) {
                    /* try { // try from 009047e4 to 00a047eb has its CatchHandler @ 00904df0 */
                    /* try { // try from 009047ec to 00a0481f has its CatchHandler @ 0090461c */
      TouchTrackInfo::SetWasHandled(this_01,false,(Entity *)0x0);
    }
    Variant::~Variant(aVStack_268);
    Variant::~Variant(aVStack_298);
    Variant::~Variant(aVStack_2c8);
    Variant::~Variant(aVStack_2f8);
    Variant::~Variant(aVStack_328);
                    /* try { // try from 00904820 to 00a0482b has its CatchHandler @ 00904d90 */
    this_02 = aVStack_358;
  }
  else {
                    /* try { // try from 00904664 to 00a04687 has its CatchHandler @ 0090461c */
    if (**(int **)(this + 0xc0) == 0) goto LAB_00904828;
    fVar9 = *(float *)param_1;
                    /* try { // try from 00904688 to 00a0468f has its CatchHandler @ 00904d98 */
                    /* try { // try from 00904690 to 00a046a3 has its CatchHandler @ 00904da0 */
    if (((fVar9 < *(float *)(this + 0xd0)) || (*(float *)(this + 0xd8) < fVar9)) &&
       ((*(float *)(this + 0xd0) < fVar9 || (fVar9 < *(float *)(this + 0xd8))))) goto LAB_00904828;
    fVar10 = *(float *)(param_1 + 4);
                    /* try { // try from 009046a4 to 00a046af has its CatchHandler @ 00904de0 */
    if (((fVar10 < *(float *)(this + 0xd4)) || (*(float *)(this + 0xdc) < fVar10)) &&
       ((*(float *)(this + 0xd4) < fVar10 || (fVar10 < *(float *)(this + 0xdc)))))
    goto LAB_00904828;
    puVar6 = *(undefined4 **)(this + 0x98);
                    /* try { // try from 009046d4 to 00a046df has its CatchHandler @ 00904de8 */
    *puVar6 = 5;
    puVar6[4] = 1;
    if (*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
          **)(puVar6 + 10) !=
        (signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
         *)0x0) {
                    /* try { // try from 009046e4 to 00a046ff has its CatchHandler @ 00904d90 */
      boost::
      signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
      ::operator()(*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
                     **)(puVar6 + 10),(Variant *)puVar6);
      fVar9 = *(float *)param_1;
      fVar10 = *(float *)(param_1 + 4);
    }
    local_5d8 = &DAT_016128e8;
    uStack_540 = 0;
    local_568[0] = 3;
    local_590 = *(undefined8 *)(this + 0x28);
    uStack_570 = 0;
    local_598[0] = 6;
    uStack_5a0 = 0;
    local_5c8[0] = 5;
    uStack_5d0 = 0;
    local_5f8[0] = 5;
    local_5e8 = 1;
    local_5b8 = param_2;
    local_5a8 = local_5d8;
    local_578 = local_5d8;
    local_558 = fVar9;
    fStack_554 = fVar10;
    local_548 = local_5d8;
    VariantList::VariantList(aVStack_538,local_568,local_598,local_5c8,local_5f8);
    Variant::~Variant((Variant *)local_5f8);
    Variant::~Variant((Variant *)local_5c8);
    Variant::~Variant((Variant *)local_598);
    Variant::~Variant((Variant *)local_568);
    if (**(int **)(this + 200) == 0) {
      TouchTrackInfo::SetWasHandled(this_01,true,*(Entity **)(this + 0x28));
    }
    lVar8 = *(long *)(this + 0x28);
    *(uint *)(this + 0xe0) = param_2;
    FUN_010edbf8(&local_628,"OnTouchStart",auStack_630);
    psVar5 = (signal1<void,VariantList*,boost::last_value<void>,int,std::less<int>,boost::function<void(VariantList*)>>
              *)VariantDB::GetFunction((VariantDB *)(lVar8 + 0x70),(string *)&local_628);
    boost::
    signal1<void,VariantList*,boost::last_value<void>,int,std::less<int>,boost::function<void(VariantList*)>>
    ::operator()(psVar5,aVStack_538);
    if ((undefined8 *)(local_628 + -0x18) != &DAT_016128d0) {
      piVar7 = (int *)(local_628 + -8);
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
        operator_delete((undefined8 *)(local_628 + -0x18));
      }
    }
    lVar8 = *(long *)(this + 0x28);
    FUN_010edbf8(&local_638,"OnOverStart",auStack_640);
    psVar5 = (signal1<void,VariantList*,boost::last_value<void>,int,std::less<int>,boost::function<void(VariantList*)>>
              *)VariantDB::GetFunction((VariantDB *)(lVar8 + 0x70),(string *)&local_638);
    boost::
    signal1<void,VariantList*,boost::last_value<void>,int,std::less<int>,boost::function<void(VariantList*)>>
    ::operator()(psVar5,aVStack_538);
                    /* try { // try from 00904aa4 to 00a04abb has its CatchHandler @ 00904b3c */
    if ((undefined8 *)(local_638 + -0x18) != &DAT_016128d0) {
      piVar7 = (int *)(local_638 + -8);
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
        operator_delete((undefined8 *)(local_638 + -0x18));
      }
    }
    Variant::~Variant(aVStack_448);
                    /* try { // try from 00904ac0 to 00a04ac7 has its CatchHandler @ 00904ba8 */
    Variant::~Variant(aVStack_478);
                    /* try { // try from 00904ac8 to 00a04adb has its CatchHandler @ 00904bb4 */
    Variant::~Variant(aVStack_4a8);
    Variant::~Variant(aVStack_4d8);
                    /* try { // try from 00904adc to 00a0516f has its CatchHandler @ 0090461c */
    Variant::~Variant(aVStack_508);
    this_02 = aVStack_538;
  }
LAB_00904824:
  Variant::~Variant((Variant *)this_02);
LAB_00904828:
                    /* try { // try from 0090482c to 00a0483f has its CatchHandler @ 00904eb0 */
  if (lVar4 != local_58) {
    __stack_chk_fail();
  }
                    /* try { // try from 00904844 to 00a04847 has its CatchHandler @ 00904f38 */
  return;
}