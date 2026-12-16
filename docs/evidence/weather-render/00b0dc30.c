
/* WARNING: Removing unreachable block (ram,0x00b0deb4) */
/* WARNING: Removing unreachable block (ram,0x00b0df3c) */
/* WARNING: Removing unreachable block (ram,0x00b0df5c) */
/* WARNING: Removing unreachable block (ram,0x00b0ded4) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Customizable::SetupScrollingBackground(int, int, std::string, float, float, unsigned
   int, CL_Vec2<float>, bool) */

void __thiscall
Background_Customizable::SetupScrollingBackground
          (float param_1_00,float param_2_00,Background_Customizable *this,undefined4 param_1,
          int param_2,undefined8 param_6,undefined4 param_7,undefined4 *param_8,byte param_9)

{
  int iVar1;
  char cVar2;
  bool bVar3;
  long lVar4;
  SurfaceAnim *this_00;
  undefined8 uVar5;
  int *piVar6;
  Background_Customizable *pBVar7;
  float local_910;
  float local_908;
  float local_900;
  float local_8f8;
  float local_8ec;
  float local_8e4;
  long local_8e0;
  long local_8d8 [2];
  RenderObject aRStack_8c8 [576];
  long local_688;
  long local_4a0;
  undefined4 local_498;
  undefined4 local_494;
  undefined4 local_490;
  undefined1 local_48c;
  byte local_48b;
  float local_488;
  undefined1 local_472;
  float local_370;
  float local_36c;
  float local_270;
  float local_26c;
  undefined4 local_268;
  float local_264;
  long local_260;
  undefined4 local_184;
  undefined4 local_180;
  undefined1 local_17b;
  undefined4 local_b4;
  undefined4 local_b0;
  undefined4 local_94;
  float local_90;
  long local_78;
  
  lVar4 = ___stack_chk_guard;
  local_78 = ___stack_chk_guard;
  pBVar7 = this + (long)param_2 * 8 + 0xa0;
  if (*(long *)pBVar7 == 0) {
    this_00 = operator_new(0x70);
    SurfaceAnim::SurfaceAnim(this_00);
    *(SurfaceAnim **)pBVar7 = this_00;
    *(undefined4 *)(this_00 + 0x38) = 2;
    uVar5 = GetApp();
    FUN_010f1568(&local_8e0,param_6);
    App::GetSmartFileName(local_8d8,uVar5,&local_8e0);
    Surface::LoadFile((Surface *)this_00,local_8d8,0);
    if ((undefined8 *)(local_8d8[0] + -0x18) != &DAT_016128d0) {
      piVar6 = (int *)(local_8d8[0] + -8);
                    /* try { // try from 00b0df00 to 00c0df07 has its CatchHandler @ 00b0e3b0 */
      do {
        iVar1 = *piVar6;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar6,0x10);
        if (bVar3) {
          *piVar6 = iVar1 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
                    /* try { // try from 00b0df10 to 00c0df17 has its CatchHandler @ 00b0e3c0 */
      } while (cVar2 != '\0');
      if (iVar1 < 1) {
        operator_delete((undefined8 *)(local_8d8[0] + -0x18));
      }
    }
    if ((undefined8 *)(local_8e0 + -0x18) != &DAT_016128d0) {
      piVar6 = (int *)(local_8e0 + -8);
      do {
        iVar1 = *piVar6;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar6,0x10);
        if (bVar3) {
          *piVar6 = iVar1 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
                    /* try { // try from 00b0df6c to 00c0df77 has its CatchHandler @ 00b0e3d0 */
      if (iVar1 < 1) {
        operator_delete((undefined8 *)(local_8e0 + -0x18));
                    /* try { // try from 00b0df78 to 00c0dfb7 has its CatchHandler @ 00b0e448 */
      }
    }
  }
  RenderObject::RenderObject((RenderObject *)&local_4a0);
  local_4a0 = *(long *)pBVar7;
  GetScreenRect();
  local_268 = 0;
  local_264 = local_8e4 - local_8ec;
  GetScreenRect();
  local_270 = -(local_8f8 - local_900);
  GetScreenRect();
  local_48b = param_9 & 1;
  local_488 = param_1_00 * param_2_00;
  local_26c = local_908 - local_910;
  local_17b = 1;
  local_370 = local_26c / (float)*(int *)(local_4a0 + 0x28);
  local_498 = *param_8;
  local_90 = (float)*(int *)(local_4a0 + 0x28) * local_370;
  local_494 = param_8[1];
  local_48c = 1;
  local_b0 = 4;
  local_472 = 1;
  local_94 = 1;
  local_490 = param_1;
  local_36c = local_370;
  local_184 = local_498;
  local_180 = local_494;
  local_b4 = param_7;
  RenderObject::RenderObject(aRStack_8c8,(RenderObject *)&local_4a0);
  if (*(RenderObject **)(this + 0x228) == *(RenderObject **)(this + 0x230)) {
    std::
    vector<Background_Customizable::RenderObject,std::allocator<Background_Customizable::RenderObject>>
    ::_M_emplace_back_aux<Background_Customizable::RenderObject_const&>
              ((vector<Background_Customizable::RenderObject,std::allocator<Background_Customizable::RenderObject>>
                *)(this + 0x220),aRStack_8c8);
  }
  else {
    RenderObject::RenderObject(*(RenderObject **)(this + 0x228),aRStack_8c8);
    *(long *)(this + 0x228) = *(long *)(this + 0x228) + 0x428;
  }
  if ((undefined8 *)(local_688 + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_688 + -8);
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
      operator_delete((undefined8 *)(local_688 + -0x18));
    }
  }
  if ((undefined8 *)(local_260 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 00b0de98 to 00c0dee7 has its CatchHandler @ 00b0e34c */
    piVar6 = (int *)(local_260 + -8);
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
      operator_delete((undefined8 *)(local_260 + -0x18));
                    /* try { // try from 00b0def0 to 00c0def7 has its CatchHandler @ 00b0e3a0 */
    }
  }
  if (lVar4 != local_78) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
                    /* try { // try from 00b0de58 to 00c0de67 has its CatchHandler @ 00b0e740 */
                    /* try { // try from 00b0de68 to 00c0de7b has its CatchHandler @ 00b0e30c */
  return;
}

