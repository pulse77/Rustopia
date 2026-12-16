/* GameLogicComponent::ModExistingZoom(float, bool) */
void __thiscall
GameLogicComponent::ModExistingZoom(GameLogicComponent *this,float param_1,bool param_2)
{
  char cVar1;
  bool bVar2;
  long lVar3;
  int iVar4;
  App *this_00;
  undefined4 *puVar5;
  long lVar6;
  int *piVar7;
  float fVar8;
  float fVar9;
  undefined1 auStack_78 [8];
  long local_70;
  float local_68;
  float fStack_64;
  long local_58;
  lVar3 = ___stack_chk_guard;
                    /* try { // try from 0098f204 to 00a8f33f has its CatchHandler @ 0098f0e8 */
  local_58 = ___stack_chk_guard;
  fVar9 = **(float **)(this + 0xf8);
  iVar4 = GetScreenSizeX();
  if ((iVar4 != 0x140) || (iVar4 = GetScreenSizeY(), iVar4 != 0xf0)) {
    iVar4 = GetScreenSizeX();
    fVar8 = 0.16;
    if ((iVar4 != 0xf0) || (iVar4 = GetScreenSizeY(), iVar4 != 0x140)) goto LAB_0098f268;
  }
  fVar8 = 0.1;
LAB_0098f268:
  lVar6 = *(long *)(this + 0x160);
  if ((lVar6 == 0) || ((*(char *)(lVar6 + 0x1a9) == '\0' && (*(char *)(lVar6 + 0x1aa) == '\0')))) {
    fVar8 = (float)GetBestWorldZoomForThisScreenSize();
    fVar8 = fVar8 * 0.5;
  }
  if (fVar8 <= fVar9 + param_1) {
    fVar8 = fVar9 + param_1;
  }
  fVar9 = 8.8;
  if (fVar8 <= 8.8) {
    fVar9 = fVar8;
  }
  if (param_2) {
    local_68 = fVar9;
    fStack_64 = fVar9;
    SetScale2DEntity(*(Entity **)(this + 0x28),(CL_Vec2 *)&local_68);
  }
  else {
    ScaleEntity(0xbf800000,fVar9,*(Entity **)(this + 0x28),400,1,2);
  }
  this_00 = (App *)GetApp();
  FUN_010edbf8(&local_70,"zoomSave",auStack_78);
  puVar5 = (undefined4 *)App::GetVar(this_00,(string *)&local_70);
  *puVar5 = 1;
  puVar5[4] = fVar9;
  if (*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
        **)(puVar5 + 10) !=
      (signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
       *)0x0) {
    boost::
    signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
    ::operator()(*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
                   **)(puVar5 + 10),(Variant *)puVar5);
  }
  if ((undefined8 *)(local_70 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 0098f374 to 00a8f387 has its CatchHandler @ 0098f5d8 */
    piVar7 = (int *)(local_70 + -8);
    do {
      iVar4 = *piVar7;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar2) {
        *piVar7 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
                    /* try { // try from 0098f38c to 00a8f3cb has its CatchHandler @ 0098f584 */
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_70 + -0x18));
    }
  }
  if (lVar3 != local_58) {
    __stack_chk_fail();
  }
  return;
}