/* WARNING: Removing unreachable block (ram,0x0097ea80) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* GameLogicComponent::OnSetCurrentWeather(VariantList*) */

void __thiscall
GameLogicComponent::OnSetCurrentWeather(GameLogicComponent *this,VariantList *param_1)

{
  char cVar1;
  bool bVar2;
  long lVar3;
  uint uVar4;
  World *pWVar5;
  ulong uVar6;
  long *plVar7;
  undefined8 *puVar8;
  int *piVar9;
  int iVar10;
  uint uVar11;
  code *pcVar12;
  undefined1 auStack_60 [8];
  long local_58;
  undefined1 auStack_50 [8];
  long local_48 [2];
  long local_38;

                    /* try { // try from 0097e844 to 00a7e933 has its CatchHandler @ 0097e798 */
  lVar3 = ___stack_chk_guard;
  local_38 = ___stack_chk_guard;
  pWVar5 = *(World **)(this + 0xe8);
  if ((pWVar5 == (World *)0x0) || (*(long *)(this + 0xf0) == 0)) {
    LogMsg("Can\'t set base weather, no map loaded");
    return;
  }
  if (*(int *)param_1 == 0) {
    *(undefined4 *)param_1 = 5;
    *(undefined4 *)(param_1 + 0x10) = 0;
    if (*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
          **)(param_1 + 0x28) !=
        (signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
         *)0x0) {
                    /* catch() { ... } // from try @ 0097e814 with catch @ 0097e8cc */
      boost::
      signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
      ::operator()(*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
                     **)(param_1 + 0x28),param_1);
      pWVar5 = *(World **)(this + 0xe8);
    }
  }
  iVar10 = *(int *)(param_1 + 0x10);
  uVar6 = World::GetActiveWeatherType(pWVar5);
  pWVar5 = *(World **)(this + 0xe8);
  *(short *)(pWVar5 + 0x78) = (short)iVar10;
  uVar4 = World::GetActiveWeatherType(pWVar5);
  uVar11 = (uint)uVar6;
  if (uVar11 == uVar4) {
    if (((uVar11 | 1) != 0x1d) &&
       ((0x2a < uVar11 || ((1L << (uVar6 & 0x3f) & 0x60400000000U) == 0)))) goto LAB_0097ea3c;
    WorldRenderer::InitWeather(*(WorldRenderer **)(this + 0xf0));
    plVar7 = (long *)GetAudioManager();
                    /* catch() { ... } // from try @ 0097e9e4 with catch @ 0097e934
                       catch() { ... } // from try @ 0097ea40 with catch @ 0097e934 */
    pcVar12 = *(code **)(*plVar7 + 0x20);
    FUN_010edbf8(&local_58,"audio/terraform.wav",auStack_60);
    (*pcVar12)(plVar7,&local_58,0,0,1,0);
                    /* try { // try from 0097e978 to 00a7e98b has its CatchHandler @ 0097eb98 */
    puVar8 = (undefined8 *)(local_58 + -0x18);
    if (puVar8 == &DAT_016128d0) goto LAB_0097ea3c;
    piVar9 = (int *)(local_58 + -8);
    do {
      iVar10 = *piVar9;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar9,0x10);
      if (bVar2) {
        *piVar9 = iVar10 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
  }
  else {
                    /* try { // try from 0097e9b4 to 00a7e9e3 has its CatchHandler @ 0097eb58 */
    if ((((iVar10 == 4) && (uVar11 == 0)) && (*(short *)(*(long *)(this + 0xe8) + 0x74) == 0)) ||
       (((iVar10 == 0 && (uVar11 == 4)) && (*(short *)(*(long *)(this + 0xe8) + 0x74) == 0))))
    goto LAB_0097ea3c;
    WorldRenderer::InitWeather(*(WorldRenderer **)(this + 0xf0));
                    /* try { // try from 0097e9e4 to 00a7ea0f has its CatchHandler @ 0097e934 */
    plVar7 = (long *)GetAudioManager();
    pcVar12 = *(code **)(*plVar7 + 0x20);
    FUN_010edbf8(local_48,"audio/terraform.wav",auStack_50);
                    /* try { // try from 0097ea10 to 00a7ea23 has its CatchHandler @ 0097eba0 */
    (*pcVar12)(plVar7,local_48,0,0,1,0);
    puVar8 = (undefined8 *)(local_48[0] + -0x18);
                    /* try { // try from 0097ea34 to 00a7ea3f has its CatchHandler @ 0097eba8 */
    if (puVar8 == &DAT_016128d0) goto LAB_0097ea3c;
    piVar9 = (int *)(local_48[0] + -8);
    do {
      iVar10 = *piVar9;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar9,0x10);
      if (bVar2) {
        *piVar9 = iVar10 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
  }
  if (iVar10 < 1) {
    operator_delete(puVar8);
  }
LAB_0097ea3c:
                    /* try { // try from 0097ea40 to 00a7ec5b has its CatchHandler @ 0097e934 */
  if (lVar3 == local_38) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
