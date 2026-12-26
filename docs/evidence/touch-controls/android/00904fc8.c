/* TouchHandlerArcadeComponent::HandleClickEnd(CL_Vec2<float>&, unsigned int) */
void __thiscall
TouchHandlerArcadeComponent::HandleClickEnd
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
  undefined4 *puVar6;
  int *piVar7;
  long lVar8;
  uint uVar9;
  float fVar10;
  undefined1 auStack_270 [8];
  long local_268;
  undefined1 auStack_260 [8];
  long local_258 [2];
  undefined4 local_248 [4];
  uint local_238;
  undefined1 *local_228;
  undefined8 uStack_220;
  undefined4 local_218 [4];
  uint local_208;
  undefined1 *local_1f8;
  undefined8 uStack_1f0;
  undefined4 local_1e8 [2];
  undefined8 local_1e0;
  undefined1 *local_1c8;
  undefined8 uStack_1c0;
  undefined4 local_1b8 [4];
  float local_1a8;
  undefined4 local_1a4;
  undefined1 *local_198;
  undefined8 uStack_190;
  VariantList aVStack_188 [48];
  Variant aVStack_158 [48];
  Variant aVStack_128 [48];
  Variant aVStack_f8 [48];
  Variant aVStack_c8 [48];
  Variant aVStack_98 [48];
  long local_68;
  lVar4 = ___stack_chk_guard;
  local_68 = ___stack_chk_guard;
  this_00 = (BaseApp *)GetBaseApp();
  this_01 = (TouchTrackInfo *)BaseApp::GetTouch(this_00,param_2);
  if (*(uint *)(this + 0xe0) != param_2) goto LAB_00905228;
  local_1a8 = *(float *)param_1;
  if ((local_1a8 < *(float *)(this + 0xd0)) || (*(float *)(this + 0xd8) < local_1a8)) {
    if (local_1a8 <= *(float *)(this + 0xd0)) {
      if (*(float *)(this + 0xd8) <= local_1a8) goto LAB_00905064;
      uVar9 = 0;
    }
    else {
      uVar9 = 0;
    }
  }
  else {
LAB_00905064:
    fVar10 = *(float *)(param_1 + 4);
    if ((fVar10 < *(float *)(this + 0xd4)) || (*(float *)(this + 0xdc) < fVar10)) {
      if (fVar10 <= *(float *)(this + 0xd4)) {
        uVar9 = (uint)(*(float *)(this + 0xdc) <= fVar10);
      }
      else {
        uVar9 = 0;
      }
    }
    else {
      uVar9 = 1;
    }
  }
  puVar6 = *(undefined4 **)(this + 0x98);
  *puVar6 = 5;
  puVar6[4] = 0;
  if (*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
        **)(puVar6 + 10) !=
      (signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
       *)0x0) {
    boost::
    signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
    ::operator()(*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
                   **)(puVar6 + 10),(Variant *)puVar6);
    local_1a8 = *(float *)param_1;
  }
  local_228 = &DAT_016128e8;
  uStack_190 = 0;
  local_1b8[0] = 3;
  local_1a4 = *(undefined4 *)(param_1 + 4);
  local_1e0 = *(undefined8 *)(this + 0x28);
  uStack_1c0 = 0;
  local_1e8[0] = 6;
  uStack_1f0 = 0;
  local_218[0] = 5;
  uStack_220 = 0;
  local_248[0] = 5;
  local_238 = uVar9;
  local_208 = param_2;
  local_1f8 = local_228;
  local_1c8 = local_228;
  local_198 = local_228;
  VariantList::VariantList(aVStack_188,local_1b8,local_1e8,local_218,local_248);
  Variant::~Variant((Variant *)local_248);
  Variant::~Variant((Variant *)local_218);
  Variant::~Variant((Variant *)local_1e8);
  Variant::~Variant((Variant *)local_1b8);
  lVar8 = *(long *)(this + 0x28);
  FUN_010edbf8(local_258,"OnOverEnd",auStack_260);
  psVar5 = (signal1<void,VariantList*,boost::last_value<void>,int,std::less<int>,boost::function<void(VariantList*)>>
            *)VariantDB::GetFunction((VariantDB *)(lVar8 + 0x70),(string *)local_258);
  boost::
  signal1<void,VariantList*,boost::last_value<void>,int,std::less<int>,boost::function<void(VariantList*)>>
  ::operator()(psVar5,aVStack_188);
  if ((undefined8 *)(local_258[0] + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_258[0] + -8);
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
      operator_delete((undefined8 *)(local_258[0] + -0x18));
    }
  }
  if (uVar9 != 0) {
    lVar8 = *(long *)(this + 0x28);
    FUN_010edbf8(&local_268,"OnTouchEnd",auStack_270);
                    /* try { // try from 009051ac to 00a051bf has its CatchHandler @ 009051c4 */
    psVar5 = (signal1<void,VariantList*,boost::last_value<void>,int,std::less<int>,boost::function<void(VariantList*)>>
              *)VariantDB::GetFunction((VariantDB *)(lVar8 + 0x70),(string *)&local_268);
    boost::
    signal1<void,VariantList*,boost::last_value<void>,int,std::less<int>,boost::function<void(VariantList*)>>
    ::operator()(psVar5,aVStack_188);
    if ((undefined8 *)(local_268 + -0x18) != &DAT_016128d0) {
      piVar7 = (int *)(local_268 + -8);
      do {
        iVar1 = *piVar7;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
        if (bVar3) {
          *piVar7 = iVar1 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
                    /* try { // try from 009052b4 to 00a052c7 has its CatchHandler @ 00905420 */
      } while (cVar2 != '\0');
                    /* try { // try from 009052c8 to 00a052df has its CatchHandler @ 009054ac */
      if (iVar1 < 1) {
        operator_delete((undefined8 *)(local_268 + -0x18));
      }
    }
  }
                    /* try { // try from 009051c8 to 00a051db has its CatchHandler @ 009054a4 */
  *(undefined8 *)(this + 0xe0) = 0xffffffffffffffff;
  EndPinchIfNeeded(this);
                    /* try { // try from 009051dc to 00a051df has its CatchHandler @ 00905420 */
  if (**(int **)(this + 200) == 0) {
    TouchTrackInfo::SetWasHandled(this_01,false,(Entity *)0x0);
  }
                    /* try { // try from 009051fc to 00a0520f has its CatchHandler @ 00905214 */
  Variant::~Variant(aVStack_98);
  Variant::~Variant(aVStack_c8);
  Variant::~Variant(aVStack_f8);
  Variant::~Variant(aVStack_128);
                    /* try { // try from 00905218 to 00a05257 has its CatchHandler @ 00905420 */
  Variant::~Variant(aVStack_158);
  Variant::~Variant((Variant *)aVStack_188);
LAB_00905228:
  if (lVar4 != local_68) {
    __stack_chk_fail();
  }
  return;
}