
/* WARNING: Removing unreachable block (ram,0x00b0ee9c) */
/* WARNING: Removing unreachable block (ram,0x00b0ef24) */
/* WARNING: Removing unreachable block (ram,0x00b0ef44) */
/* WARNING: Removing unreachable block (ram,0x00b0eebc) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Customizable::SetupGround(int, std::string, float, float) */

void __thiscall
Background_Customizable::SetupGround
          (undefined1 param_1_00 [16],float param_2,Background_Customizable *this,int param_1,
          undefined8 param_5)

{
  int iVar1;
  char cVar2;
  bool bVar3;
  long lVar4;
  SurfaceAnim *this_00;
  undefined8 uVar5;
  int *piVar6;
  Background_Customizable *pBVar7;
  float local_930;
  float local_928;
  float local_920;
  float local_918;
  float local_90c;
  float local_904;
  float local_8fc;
  float local_8f4;
  float local_8ec;
  float local_8e4;
  long local_8e0;
  long local_8d8 [2];
  RenderObject aRStack_8c8 [576];
  long local_688;
  undefined8 local_4a0;
  undefined4 local_498;
  float local_494;
  undefined4 local_490;
  undefined1 local_48c;
  undefined1 local_48b;
  undefined4 local_488;
  undefined4 local_484;
  undefined4 local_480;
  undefined1 local_474;
  undefined1 local_473;
  undefined1 local_472;
  float local_370;
  float local_36c;
  undefined4 local_2f0;
  undefined4 local_2ec;
  undefined4 local_270;
  float local_26c;
  float local_268;
  float local_264;
  long local_260;
  undefined4 local_258;
  undefined4 local_254;
  undefined4 local_1d8;
  undefined4 local_1d4;
  undefined4 local_1d0;
  undefined4 local_190;
  undefined4 local_18c;
  undefined4 local_188;
  undefined4 local_184;
  float local_180;
  undefined1 local_17b;
  undefined4 local_118;
  undefined1 local_114;
  undefined1 local_104;
  undefined4 local_b0;
  long local_78;
  
  lVar4 = ___stack_chk_guard;
                    /* try { // try from 00b0ebdc to 00c0ec3f has its CatchHandler @ 00b0e810 */
  local_78 = ___stack_chk_guard;
  pBVar7 = this + (long)param_1 * 8 + 0xa0;
  if (*(long *)pBVar7 == 0) {
    this_00 = operator_new(0x70);
    SurfaceAnim::SurfaceAnim(this_00);
    *(SurfaceAnim **)pBVar7 = this_00;
    *(undefined4 *)(this_00 + 0x38) = 2;
    uVar5 = GetApp();
    FUN_010f1568(&local_8e0,param_5);
                    /* try { // try from 00b0ec40 to 00c0ec53 has its CatchHandler @ 00b0f9b8 */
    App::GetSmartFileName(local_8d8,uVar5,&local_8e0);
                    /* try { // try from 00b0ec58 to 00c0ec77 has its CatchHandler @ 00b0f6c8 */
    Surface::LoadFile((Surface *)this_00,local_8d8,0);
    if ((undefined8 *)(local_8d8[0] + -0x18) != &DAT_016128d0) {
      piVar6 = (int *)(local_8d8[0] + -8);
                    /* try { // try from 00b0eee8 to 00c0eef3 has its CatchHandler @ 00b0fb20 */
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
                    /* try { // try from 00b0ef38 to 00c0ef4b has its CatchHandler @ 00b0fb80 */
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
      if (iVar1 < 1) {
        operator_delete((undefined8 *)(local_8e0 + -0x18));
      }
    }
  }
  RenderObject::RenderObject((RenderObject *)&local_4a0);
  local_4a0 = *(undefined8 *)pBVar7;
                    /* try { // try from 00b0ec94 to 00c0eca7 has its CatchHandler @ 00b0f9c0 */
  GetScreenRect();
  local_264 = local_8e4 - local_8ec;
  GetScreenRect();
                    /* try { // try from 00b0ecbc to 00c0eccb has its CatchHandler @ 00b0f9c8 */
  GetScreenRect();
                    /* try { // try from 00b0eccc to 00c0ed2f has its CatchHandler @ 00b0e810 */
  local_270 = 0;
  local_268 = (local_8f4 - local_8fc) - (local_904 - local_90c) * param_2;
  GetScreenRect();
  local_48c = 0;
  local_48b = 0;
  local_474 = 0;
  local_26c = local_918 - local_920;
  local_472 = 0;
  local_473 = 0;
  local_188 = 0;
  GetScreenRect();
                    /* try { // try from 00b0ed30 to 00c0ed33 has its CatchHandler @ 00b0fa00 */
                    /* try { // try from 00b0ed34 to 00c0ed4b has its CatchHandler @ 00b0e810 */
                    /* try { // try from 00b0ed4c to 00c0ed4f has its CatchHandler @ 00b0fa08 */
                    /* try { // try from 00b0ed50 to 00c0ed5b has its CatchHandler @ 00b0e810 */
  local_370 = (local_928 - local_930) / (float)*(int *)(*(long *)pBVar7 + 0x28);
  local_36c = (local_264 - local_268) / (float)*(int *)(*(long *)pBVar7 + 0x2c);
                    /* try { // try from 00b0ed5c to 00c0ed6f has its CatchHandler @ 00b0fa1c */
  local_2f0 = 0;
  local_2ec = 0;
  local_484 = 0;
  local_480 = 0;
                    /* try { // try from 00b0ed74 to 00c0ed97 has its CatchHandler @ 00b0f714 */
  local_488 = 0;
  local_17b = 1;
  local_490 = 80000;
  local_1d8 = 1;
  local_1d4 = 1;
  local_258 = 0;
  local_254 = 0;
  local_498 = 0;
  local_494 = local_268;
                    /* try { // try from 00b0ed98 to 00c0edab has its CatchHandler @ 00b0fa24 */
  local_184 = 0;
  local_180 = local_268;
  local_190 = 0;
  local_1d0 = 0;
  local_18c = 1;
  local_118 = 0;
  local_114 = 0;
  local_104 = 0;
  local_b0 = 0;
  RenderObject::RenderObject(aRStack_8c8,(RenderObject *)&local_4a0);
                    /* try { // try from 00b0edd4 to 00c0eddf has its CatchHandler @ 00b0fc34 */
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
                    /* try { // try from 00b0ee0c to 00c0ee3b has its CatchHandler @ 00b0fc30 */
  if ((undefined8 *)(local_688 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 00b0ee58 to 00c0ee6b has its CatchHandler @ 00b0fab8 */
    piVar6 = (int *)(local_688 + -8);
    do {
      iVar1 = *piVar6;
                    /* try { // try from 00b0ee6c to 00c0ee77 has its CatchHandler @ 00b0fac0 */
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar6,0x10);
      if (bVar3) {
        *piVar6 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
                    /* try { // try from 00b0eeb0 to 00c0eec3 has its CatchHandler @ 00b0fb08 */
      operator_delete((undefined8 *)(local_688 + -0x18));
    }
  }
  if ((undefined8 *)(local_260 + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_260 + -8);
    do {
                    /* try { // try from 00b0ee88 to 00c0ee9b has its CatchHandler @ 00b0faf8 */
      iVar1 = *piVar6;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar6,0x10);
      if (bVar3) {
        *piVar6 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
                    /* try { // try from 00b0eec8 to 00c0eed3 has its CatchHandler @ 00b0fb10 */
    if (iVar1 < 1) {
                    /* try { // try from 00b0eed4 to 00c0eee7 has its CatchHandler @ 00b0fb18 */
      operator_delete((undefined8 *)(local_260 + -0x18));
    }
  }
  if (lVar4 != local_78) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
                    /* try { // try from 00b0ee3c to 00c0ee57 has its CatchHandler @ 00b0e810 */
  return;
}

