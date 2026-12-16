/* TouchHandlerArcadeComponent::HandleClickMoveSecond(CL_Vec2<float>&, unsigned int) */
void __thiscall
TouchHandlerArcadeComponent::HandleClickMoveSecond
          (TouchHandlerArcadeComponent *this,CL_Vec2 *param_1,uint param_2)
{
  int iVar1;
  undefined4 uVar2;
  char cVar3;
  bool bVar4;
  long lVar5;
  BaseApp *pBVar6;
  long lVar7;
  long lVar8;
  undefined8 uVar9;
  signal1<void,VariantList*,boost::last_value<void>,int,std::less<int>,boost::function<void(VariantList*)>>
  *psVar10;
  undefined8 extraout_x1;
  int *piVar11;
  float fVar12;
  float fVar13;
  float extraout_s0;
  undefined1 auVar14 [16];
  undefined1 auStack_218 [8];
  long local_210;
  undefined1 auStack_208 [8];
  long local_200;
  CL_Vec2<float> aCStack_1f8 [8];
  float local_1f0;
  float fStack_1ec;
  float local_1e8;
  float fStack_1e4;
  undefined4 local_1d8 [4];
  float local_1c8;
  undefined1 *local_1b8;
  undefined8 uStack_1b0;
  undefined4 local_1a8 [2];
  undefined8 local_1a0;
  undefined1 *local_188;
  undefined8 uStack_180;
  VariantList aVStack_178 [48];
  Variant aVStack_148 [48];
  Variant aVStack_118 [48];
  Variant aVStack_e8 [48];
  Variant aVStack_b8 [48];
  Variant aVStack_88 [48];
  long local_58;
  lVar5 = ___stack_chk_guard;
  auVar14._8_8_ = param_1;
  auVar14._0_8_ = this;
                    /* try { // try from 009054bc to 00a054c7 has its CatchHandler @ 009056f0 */
  local_58 = ___stack_chk_guard;
                    /* try { // try from 009054dc to 00a054e3 has its CatchHandler @ 009056f8 */
                    /* try { // try from 009054e4 to 00a05557 has its CatchHandler @ 00905170 */
  if (*(uint *)(this + 0xe4) == param_2) {
    pBVar6 = (BaseApp *)GetBaseApp();
    lVar7 = BaseApp::GetTouch(pBVar6,param_2);
    local_1e8 = *(float *)(this + 0xe8) - *(float *)(this + 0xf0);
    fStack_1e4 = *(float *)(this + 0xec) - *(float *)(this + 0xf4);
    fVar12 = (float)CL_Vec2<float>::length((CL_Vec2<float> *)&local_1e8);
    pBVar6 = (BaseApp *)GetBaseApp();
    lVar8 = BaseApp::GetTouch(pBVar6,*(int *)(this + 0xe0));
    local_1f0 = *(float *)(lVar8 + 4) - *(float *)(lVar7 + 4);
    fStack_1ec = *(float *)(lVar8 + 8) - *(float *)(lVar7 + 8);
    fVar13 = (float)CL_Vec2<float>::length((CL_Vec2<float> *)&local_1f0);
    GetScreenSize();
    uVar9 = CL_Vec2<float>::length(aCStack_1f8);
    auVar14._8_8_ = extraout_x1;
    auVar14._0_8_ = uVar9;
                    /* try { // try from 00905558 to 00a0555b has its CatchHandler @ 0090580c */
    fVar12 = (fVar12 - fVar13) / extraout_s0;
    if (this[0xf8] == (TouchHandlerArcadeComponent)0x0) {
      if (ABS(fVar12) <= 0.05) goto LAB_009056a0;
      lVar8 = *(long *)(this + 0x28);
      this[0xf8] = (TouchHandlerArcadeComponent)0x1;
      FUN_010edbf8(&local_200,"OnPinchStart",auStack_208);
      psVar10 = (signal1<void,VariantList*,boost::last_value<void>,int,std::less<int>,boost::function<void(VariantList*)>>
                 *)VariantDB::GetFunction((VariantDB *)(lVar8 + 0x70),(string *)&local_200);
                    /* try { // try from 009055a4 to 00a055a7 has its CatchHandler @ 009055ac */
      boost::
      signal1<void,VariantList*,boost::last_value<void>,int,std::less<int>,boost::function<void(VariantList*)>>
      ::operator()(psVar10,(VariantList *)0x0);
                    /* try { // try from 009055a8 to 00a05873 has its CatchHandler @ 00905170 */
      if ((undefined8 *)(local_200 + -0x18) != &DAT_016128d0) {
        piVar11 = (int *)(local_200 + -8);
        do {
          iVar1 = *piVar11;
          cVar3 = '\x01';
          bVar4 = (bool)ExclusiveMonitorPass(piVar11,0x10);
          if (bVar4) {
            *piVar11 = iVar1 + -1;
            cVar3 = ExclusiveMonitorsStatus();
          }
        } while (cVar3 != '\0');
        if (iVar1 < 1) {
          operator_delete((undefined8 *)(local_200 + -0x18));
        }
      }
    }
    local_1a0 = *(undefined8 *)(this + 0x28);
    local_1c8 = -fVar12;
    local_1b8 = &DAT_016128e8;
    uStack_180 = 0;
    local_1a8[0] = 6;
    uStack_1b0 = 0;
    local_1d8[0] = 1;
    local_188 = local_1b8;
    VariantList::VariantList(aVStack_178,local_1a8,local_1d8);
    Variant::~Variant((Variant *)local_1d8);
    Variant::~Variant((Variant *)local_1a8);
    lVar8 = *(long *)(this + 0x28);
    FUN_010edbf8(&local_210,"OnPinchMod",auStack_218);
    psVar10 = (signal1<void,VariantList*,boost::last_value<void>,int,std::less<int>,boost::function<void(VariantList*)>>
               *)VariantDB::GetFunction((VariantDB *)(lVar8 + 0x70),(string *)&local_210);
    boost::
    signal1<void,VariantList*,boost::last_value<void>,int,std::less<int>,boost::function<void(VariantList*)>>
    ::operator()(psVar10,aVStack_178);
    if ((undefined8 *)(local_210 + -0x18) != &DAT_016128d0) {
      piVar11 = (int *)(local_210 + -8);
      do {
        iVar1 = *piVar11;
        cVar3 = '\x01';
        bVar4 = (bool)ExclusiveMonitorPass(piVar11,0x10);
        if (bVar4) {
          *piVar11 = iVar1 + -1;
          cVar3 = ExclusiveMonitorsStatus();
        }
      } while (cVar3 != '\0');
      if (iVar1 < 1) {
        operator_delete((undefined8 *)(local_210 + -0x18));
      }
    }
    uVar2 = *(undefined4 *)(lVar7 + 8);
    *(undefined4 *)(this + 0xf0) = *(undefined4 *)(lVar7 + 4);
    *(undefined4 *)(this + 0xf4) = uVar2;
    pBVar6 = (BaseApp *)GetBaseApp();
    lVar7 = BaseApp::GetTouch(pBVar6,*(int *)(this + 0xe0));
    uVar2 = *(undefined4 *)(lVar7 + 8);
    *(undefined4 *)(this + 0xe8) = *(undefined4 *)(lVar7 + 4);
    *(undefined4 *)(this + 0xec) = uVar2;
    Variant::~Variant(aVStack_88);
    Variant::~Variant(aVStack_b8);
    Variant::~Variant(aVStack_e8);
    Variant::~Variant(aVStack_118);
    Variant::~Variant(aVStack_148);
    auVar14 = Variant::~Variant((Variant *)aVStack_178);
  }
LAB_009056a0:
  if (lVar5 != local_58) {
    __stack_chk_fail(auVar14._0_8_,auVar14._8_8_);
  }
  return;
}