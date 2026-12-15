
/* WARNING: Removing unreachable block (ram,0x00b0e978) */
/* WARNING: Removing unreachable block (ram,0x00b0ea00) */
/* WARNING: Removing unreachable block (ram,0x00b0ea20) */
/* WARNING: Removing unreachable block (ram,0x00b0e998) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Customizable::SetupSky(int, std::string, float, float) */

void __thiscall
Background_Customizable::SetupSky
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
  float local_900;
  float local_8f8;
  float local_8f0;
  float local_8e8;
  float local_8dc;
  float local_8d4;
  long local_8d0;
  long local_8c8 [2];
  RenderObject aRStack_8b8 [576];
  long local_678;
  undefined8 local_490;
  undefined4 local_488;
  undefined4 local_484;
  undefined4 local_480;
  undefined1 local_47c;
  undefined1 local_47b;
  undefined4 local_478;
  undefined4 local_474;
  undefined4 local_470;
  undefined1 local_464;
  undefined1 local_463;
  undefined1 local_462;
  float local_360;
  float local_35c;
  undefined4 local_2e0;
  undefined4 local_2dc;
  undefined4 local_260;
  float local_25c;
  undefined4 local_258;
  float local_254;
  long local_250;
  undefined4 local_248;
  undefined4 local_244;
  undefined4 local_1c8;
  undefined4 local_1c4;
  undefined4 local_1c0;
  undefined4 local_180;
  undefined4 local_17c;
  undefined4 local_178;
  undefined4 local_174;
  undefined4 local_170;
  undefined1 local_16b;
  undefined4 local_108;
  undefined1 local_104;
  undefined1 local_f4;
  undefined4 local_a0;
  long local_68;
  
  lVar4 = ___stack_chk_guard;
  local_68 = ___stack_chk_guard;
  pBVar7 = this + (long)param_1 * 8 + 0xa0;
  if (*(long *)pBVar7 == 0) {
    this_00 = operator_new(0x70);
    SurfaceAnim::SurfaceAnim(this_00);
    *(SurfaceAnim **)pBVar7 = this_00;
    *(undefined4 *)(this_00 + 0x38) = 2;
                    /* catch() { ... } // from try @ 00b0de58 with catch @ 00b0e740 */
    uVar5 = GetApp();
                    /* catch() { ... } // from try @ 00b0db84 with catch @ 00b0e74c */
    FUN_010f1568(&local_8d0,param_5);
                    /* catch() { ... } // from try @ 00b0db98 with catch @ 00b0e754 */
    App::GetSmartFileName(local_8c8,uVar5,&local_8d0);
    Surface::LoadFile((Surface *)this_00,local_8c8,0);
    if ((undefined8 *)(local_8c8[0] + -0x18) != &DAT_016128d0) {
      piVar6 = (int *)(local_8c8[0] + -8);
      do {
        iVar1 = *piVar6;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar6,0x10);
        if (bVar3) {
          *piVar6 = iVar1 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
                    /* try { // try from 00b0e9d4 to 00c0ea03 has its CatchHandler @ 00b0e810 */
      } while (cVar2 != '\0');
      if (iVar1 < 1) {
                    /* try { // try from 00b0ea18 to 00c0ea27 has its CatchHandler @ 00b0f8b0 */
        operator_delete((undefined8 *)(local_8c8[0] + -0x18));
      }
    }
    if ((undefined8 *)(local_8d0 + -0x18) != &DAT_016128d0) {
      piVar6 = (int *)(local_8d0 + -8);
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
                    /* try { // try from 00b0ea38 to 00c0ea4b has its CatchHandler @ 00b0f8e8 */
        operator_delete((undefined8 *)(local_8d0 + -0x18));
      }
    }
  }
  RenderObject::RenderObject((RenderObject *)&local_490);
  local_490 = *(undefined8 *)pBVar7;
                    /* catch() { ... } // from try @ 00b0e28c with catch @ 00b0e7a8 */
  GetScreenRect();
  local_258 = 0;
  local_260 = 0;
  local_254 = (local_8d4 - local_8dc) * param_2;
  GetScreenRect();
                    /* catch() { ... } // from try @ 00b0e278 with catch @ 00b0e7e0 */
  local_47c = 0;
  local_47b = 0;
  local_464 = 0;
  local_25c = local_8e8 - local_8f0;
  local_462 = 0;
  local_463 = 0;
  local_178 = 0;
  GetScreenRect();
                    /* catch() { ... } // from try @ 00b0e874 with catch @ 00b0e810
                       catch() { ... } // from try @ 00b0e9d4 with catch @ 00b0e810
                       catch() { ... } // from try @ 00b0ea80 with catch @ 00b0e810
                       catch() { ... } // from try @ 00b0ebdc with catch @ 00b0e810
                       catch() { ... } // from try @ 00b0eccc with catch @ 00b0e810
                       catch() { ... } // from try @ 00b0ed34 with catch @ 00b0e810
                       catch() { ... } // from try @ 00b0ed50 with catch @ 00b0e810
                       catch() { ... } // from try @ 00b0ee3c with catch @ 00b0e810
                       catch() { ... } // from try @ 00b0ef8c with catch @ 00b0e810
                       catch() { ... } // from try @ 00b0f00c with catch @ 00b0e810
                       catch() { ... } // from try @ 00b0fab0 with catch @ 00b0e810 */
  local_2e0 = 0;
  local_2dc = 0;
  local_360 = (local_8f8 - local_900) / (float)*(int *)(*(long *)pBVar7 + 0x28);
  local_474 = 0;
  local_35c = local_254 / (float)*(int *)(*(long *)pBVar7 + 0x2c);
                    /* try { // try from 00b0e850 to 00c0e863 has its CatchHandler @ 00b0f7f4 */
  local_470 = 0;
  local_478 = 0;
  local_16b = 1;
  local_480 = 99999;
  local_1c8 = 1;
                    /* try { // try from 00b0e864 to 00c0e873 has its CatchHandler @ 00b0f7fc */
  local_1c4 = 1;
  local_248 = 0;
  local_244 = 0;
  local_488 = 0;
                    /* try { // try from 00b0e874 to 00c0e91b has its CatchHandler @ 00b0e810 */
  local_484 = 0;
  local_174 = 0;
  local_170 = 0;
  local_180 = 0;
  local_1c0 = 0;
  local_17c = 1;
  local_108 = 0;
  local_104 = 0;
  local_f4 = 0;
  local_a0 = 0;
  RenderObject::RenderObject(aRStack_8b8,(RenderObject *)&local_490);
  if (*(RenderObject **)(this + 0x228) == *(RenderObject **)(this + 0x230)) {
    std::
    vector<Background_Customizable::RenderObject,std::allocator<Background_Customizable::RenderObject>>
    ::_M_emplace_back_aux<Background_Customizable::RenderObject_const&>
              ((vector<Background_Customizable::RenderObject,std::allocator<Background_Customizable::RenderObject>>
                *)(this + 0x220),aRStack_8b8);
  }
  else {
    RenderObject::RenderObject(*(RenderObject **)(this + 0x228),aRStack_8b8);
    *(long *)(this + 0x228) = *(long *)(this + 0x228) + 0x428;
  }
  if ((undefined8 *)(local_678 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 00b0e934 to 00c0e953 has its CatchHandler @ 00b0f67c */
    piVar6 = (int *)(local_678 + -8);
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
      operator_delete((undefined8 *)(local_678 + -0x18));
    }
  }
  if ((undefined8 *)(local_250 + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_250 + -8);
    do {
                    /* try { // try from 00b0e964 to 00c0e977 has its CatchHandler @ 00b0f850 */
      iVar1 = *piVar6;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar6,0x10);
      if (bVar3) {
        *piVar6 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
                    /* try { // try from 00b0e9b0 to 00c0e9d3 has its CatchHandler @ 00b0f860 */
      operator_delete((undefined8 *)(local_250 + -0x18));
    }
  }
  if (lVar4 != local_68) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
                    /* try { // try from 00b0e91c to 00c0e92f has its CatchHandler @ 00b0f83c */
  return;
}

