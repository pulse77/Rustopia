/* TouchHandlerArcadeComponent::HandleClickStart(CL_Vec2<float>&, unsigned int) */
void __thiscall
TouchHandlerArcadeComponent::HandleClickStart
          (TouchHandlerArcadeComponent *this,CL_Vec2 *param_1,uint param_2)
{
  char cVar1;
  bool bVar2;
  long lVar3;
  BaseApp *this_00;
  TouchTrackInfo *this_01;
  signal1<void,VariantList*,boost::last_value<void>,int,std::less<int>,boost::function<void(VariantList*)>>
  *psVar4;
  undefined4 *puVar5;
  int iVar6;
  int *piVar7;
  long lVar8;
  float fVar9;
  undefined1 auStack_268 [8];
  long local_260;
  undefined1 auStack_258 [8];
  long local_250;
  undefined4 local_248;
  undefined4 local_244;
  undefined4 local_238 [4];
  undefined4 local_228;
  undefined1 *local_218;
  undefined8 uStack_210;
  undefined4 local_208 [4];
  uint local_1f8;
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
  lVar3 = ___stack_chk_guard;
  local_58 = ___stack_chk_guard;
  piVar7 = *(int **)(this + 0x98);
                    /* try { // try from 00903eb4 to 00a03ebb has its CatchHandler @ 00904000 */
  if (*piVar7 == 0) {
    *piVar7 = 5;
    piVar7[4] = 0;
    if (*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
          **)(piVar7 + 10) !=
        (signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
         *)0x0) {
      boost::
      signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
      ::operator()(*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
                     **)(piVar7 + 10),(Variant *)piVar7);
    }
  }
  if (piVar7[4] != 0) {
    if (lVar3 == local_58) {
                    /* try { // try from 00903efc to 00a03eff has its CatchHandler @ 00903ff4 */
      LogMsg("Ignoring click start because we\'re already \'down\'.  Shouldn\'t be possible really."
            );
      return;
    }
    goto LAB_009041ec;
  }
  fVar9 = *(float *)param_1;
                    /* try { // try from 00903f30 to 00a03f33 has its CatchHandler @ 00903ff8 */
  if (((*(float *)(this + 0xd0) <= fVar9) && (fVar9 <= *(float *)(this + 0xd8))) ||
     ((fVar9 <= *(float *)(this + 0xd0) && (*(float *)(this + 0xd8) <= fVar9)))) {
                    /* try { // try from 00903f48 to 00a03f4f has its CatchHandler @ 00904004 */
    fVar9 = *(float *)(param_1 + 4);
    if (((*(float *)(this + 0xd4) <= fVar9) && (fVar9 <= *(float *)(this + 0xdc))) ||
       ((fVar9 <= *(float *)(this + 0xd4) && (*(float *)(this + 0xdc) <= fVar9)))) {
      this_00 = (BaseApp *)GetBaseApp();
      this_01 = (TouchTrackInfo *)BaseApp::GetTouch(this_00,param_2);
                    /* try { // try from 00903f8c to 00a03f8f has its CatchHandler @ 00903ffc */
      iVar6 = **(int **)(this + 200);
      if (iVar6 == 1) {
        if (*(uint *)(this + 0xe0) == param_2) {
                    /* try { // try from 00903fa4 to 00a03fab has its CatchHandler @ 00904008 */
          local_248 = *(undefined4 *)param_1;
          local_244 = *(undefined4 *)(param_1 + 4);
          ReleaseClick(this,&local_248,param_2);
          iVar6 = **(int **)(this + 200);
          goto LAB_00903fcc;
        }
      }
      else {
LAB_00903fcc:
        if (iVar6 == 0) {
          TouchTrackInfo::SetWasHandled(this_01,true,*(Entity **)(this + 0x28));
        }
      }
                    /* try { // try from 00903fe0 to 00a03fe3 has its CatchHandler @ 0090400c */
      puVar5 = *(undefined4 **)(this + 0x98);
      *(uint *)(this + 0xe0) = param_2;
      *puVar5 = 5;
      puVar5[4] = 1;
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
      local_198 = *(undefined4 *)param_1;
      local_194 = *(undefined4 *)(param_1 + 4);
      local_1d0 = *(undefined8 *)(this + 0x28);
      uStack_1b0 = 0;
      local_1d8[0] = 6;
      uStack_1e0 = 0;
      local_208[0] = 5;
      uStack_210 = 0;
      local_238[0] = 5;
      local_228 = 1;
                    /* try { // try from 00904064 to 00a04067 has its CatchHandler @ 00904128 */
      local_1f8 = param_2;
      local_1e8 = local_218;
      local_1b8 = local_218;
      local_188 = local_218;
      VariantList::VariantList(aVStack_178,local_1a8,local_1d8,local_208,local_238);
      Variant::~Variant((Variant *)local_238);
                    /* try { // try from 0090407c to 00a04083 has its CatchHandler @ 00904130 */
      Variant::~Variant((Variant *)local_208);
      Variant::~Variant((Variant *)local_1d8);
      Variant::~Variant((Variant *)local_1a8);
      lVar8 = *(long *)(this + 0x28);
      FUN_010edbf8(&local_250,"OnTouchStart",auStack_258);
      psVar4 = (signal1<void,VariantList*,boost::last_value<void>,int,std::less<int>,boost::function<void(VariantList*)>>
                *)VariantDB::GetFunction((VariantDB *)(lVar8 + 0x70),(string *)&local_250);
                    /* try { // try from 009040b8 to 00a040bb has its CatchHandler @ 00904138 */
      boost::
      signal1<void,VariantList*,boost::last_value<void>,int,std::less<int>,boost::function<void(VariantList*)>>
      ::operator()(psVar4,aVStack_178);
      if ((undefined8 *)(local_250 + -0x18) != &DAT_016128d0) {
        piVar7 = (int *)(local_250 + -8);
        do {
          iVar6 = *piVar7;
          cVar1 = '\x01';
          bVar2 = (bool)ExclusiveMonitorPass(piVar7,0x10);
          if (bVar2) {
            *piVar7 = iVar6 + -1;
            cVar1 = ExclusiveMonitorsStatus();
          }
        } while (cVar1 != '\0');
        if (iVar6 < 1) {
          operator_delete((undefined8 *)(local_250 + -0x18));
        }
      }
      lVar8 = *(long *)(this + 0x28);
      FUN_010edbf8(&local_260,"OnOverStart",auStack_268);
      psVar4 = (signal1<void,VariantList*,boost::last_value<void>,int,std::less<int>,boost::function<void(VariantList*)>>
                *)VariantDB::GetFunction((VariantDB *)(lVar8 + 0x70),(string *)&local_260);
      boost::
      signal1<void,VariantList*,boost::last_value<void>,int,std::less<int>,boost::function<void(VariantList*)>>
      ::operator()(psVar4,aVStack_178);
                    /* try { // try from 009040f8 to 00a040fb has its CatchHandler @ 0090412c */
      if ((undefined8 *)(local_260 + -0x18) != &DAT_016128d0) {
        piVar7 = (int *)(local_260 + -8);
        do {
          iVar6 = *piVar7;
          cVar1 = '\x01';
          bVar2 = (bool)ExclusiveMonitorPass(piVar7,0x10);
          if (bVar2) {
            *piVar7 = iVar6 + -1;
            cVar1 = ExclusiveMonitorsStatus();
          }
        } while (cVar1 != '\0');
        if (iVar6 < 1) {
          operator_delete((undefined8 *)(local_260 + -0x18));
        }
      }
                    /* try { // try from 00904110 to 00a04117 has its CatchHandler @ 00904134 */
      Variant::~Variant(aVStack_88);
      Variant::~Variant(aVStack_b8);
      Variant::~Variant(aVStack_e8);
                        */
      Variant::~Variant(aVStack_118);
                        */
                        */
      Variant::~Variant(aVStack_148);
                        */
                        */
      Variant::~Variant((Variant *)aVStack_178);
    }
  }
  if (lVar3 == local_58) {
    return;
  }
LAB_009041ec:
  __stack_chk_fail();
}