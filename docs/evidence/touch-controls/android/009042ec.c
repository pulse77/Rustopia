/* TouchHandlerArcadeComponent::ReleaseClick(CL_Vec2<float>, unsigned int) */
void __thiscall
TouchHandlerArcadeComponent::ReleaseClick
          (TouchHandlerArcadeComponent *this,undefined4 *param_2,undefined4 param_3)
{
  int iVar1;
  char cVar2;
  bool bVar3;
  long lVar4;
  signal1<void,VariantList*,boost::last_value<void>,int,std::less<int>,boost::function<void(VariantList*)>>
  *this_00;
  undefined4 *puVar5;
  int *piVar6;
  long lVar7;
  undefined1 auStack_250 [8];
  long local_248 [2];
  undefined4 local_238 [4];
  undefined4 local_228;
  undefined1 *local_218;
  undefined8 uStack_210;
  undefined4 local_208 [4];
  undefined4 local_1f8;
  undefined1 *local_1e8;
  undefined8 uStack_1e0;
  undefined4 local_1d8 [2];
  undefined8 local_1d0;
  undefined1 *local_1b8;
  undefined8 uStack_1b0;
  undefined4 local_1a8 [4];
  undefined4 local_198;
  undefined4 local_194;
  undefined1 *local_188;
  undefined8 uStack_180;
  VariantList aVStack_178 [48];
  Variant aVStack_148 [48];
  Variant aVStack_118 [48];
  Variant aVStack_e8 [48];
  Variant aVStack_b8 [48];
  Variant aVStack_88 [48];
  long local_58;
  lVar4 = ___stack_chk_guard;
  local_58 = ___stack_chk_guard;
  puVar5 = *(undefined4 **)(this + 0x98);
  *puVar5 = 5;
  puVar5[4] = 0;
  if (*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
        **)(puVar5 + 10) !=
      (signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
       *)0x0) {
    boost::
    signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
    ::operator()(*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
                   **)(puVar5 + 10),(Variant *)puVar5);
  }
  local_218 = &DAT_016128e8;
  uStack_180 = 0;
  local_1a8[0] = 3;
  local_198 = *param_2;
  local_194 = param_2[1];
  local_1d0 = *(undefined8 *)(this + 0x28);
  uStack_1b0 = 0;
  local_1d8[0] = 6;
  uStack_1e0 = 0;
  local_208[0] = 5;
  uStack_210 = 0;
  local_238[0] = 5;
  local_228 = 0;
  local_1f8 = param_3;
  local_1e8 = local_218;
  local_1b8 = local_218;
  local_188 = local_218;
  VariantList::VariantList(aVStack_178,local_1a8,local_1d8,local_208,local_238);
  Variant::~Variant((Variant *)local_238);
  Variant::~Variant((Variant *)local_208);
  Variant::~Variant((Variant *)local_1d8);
  Variant::~Variant((Variant *)local_1a8);
  lVar7 = *(long *)(this + 0x28);
  FUN_010edbf8(local_248,"OnOverEnd",auStack_250);
                    /* try { // try from 009043ec to 00a043ef has its CatchHandler @ 009044a8 */
                    /* try { // try from 009043f0 to 00a04597 has its CatchHandler @ 0090413c */
  this_00 = (signal1<void,VariantList*,boost::last_value<void>,int,std::less<int>,boost::function<void(VariantList*)>>
             *)VariantDB::GetFunction((VariantDB *)(lVar7 + 0x70),(string *)local_248);
  boost::
  signal1<void,VariantList*,boost::last_value<void>,int,std::less<int>,boost::function<void(VariantList*)>>
  ::operator()(this_00,aVStack_178);
  if ((undefined8 *)(local_248[0] + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_248[0] + -8);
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
      operator_delete((undefined8 *)(local_248[0] + -0x18));
    }
  }
  *(undefined8 *)(this + 0xe0) = 0xffffffffffffffff;
  EndPinchIfNeeded(this);
  Variant::~Variant(aVStack_88);
  Variant::~Variant(aVStack_b8);
  Variant::~Variant(aVStack_e8);
  Variant::~Variant(aVStack_118);
  Variant::~Variant(aVStack_148);
  Variant::~Variant((Variant *)aVStack_178);
  if (lVar4 != local_58) {
    __stack_chk_fail();
  }
  return;
}