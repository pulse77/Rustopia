/* WARNING: Removing unreachable block (ram,0x00b1be80) */
/* WARNING: Removing unreachable block (ram,0x00b1be40) */
/* WARNING: Removing unreachable block (ram,0x00b1be60) */
/* WARNING: Removing unreachable block (ram,0x00b1bea0) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Warp::Background_Warp() */

void __thiscall Background_Warp::Background_Warp(Background_Warp *this)

{
  Surface *this_00;
  int iVar1;
  char cVar2;
  bool bVar3;
  long lVar4;
  undefined8 uVar5;
  int *piVar6;
  SurfaceAnim *this_01;
  undefined1 auStack_80 [8];
  long local_78;
  long local_70;
  undefined1 auStack_68 [8];
  long local_60;
  long local_58 [2];
  long local_48;

  lVar4 = ___stack_chk_guard;
                    /* try { // try from 00b1bc44 to 00c1bc4f has its CatchHandler @ 00b1c35c */
  local_48 = ___stack_chk_guard;
  Background::Background((Background *)this);
  this_01 = (SurfaceAnim *)(this + 0xa0);
  *(undefined ***)this = &PTR__Background_Warp_0147f1b0;
  SurfaceAnim::SurfaceAnim(this_01);
  this_00 = (Surface *)(this + 0x110);
                    /* try { // try from 00b1bc84 to 00c1bc9b has its CatchHandler @ 00b1c8bc */
  Surface::Surface(this_00);
  *(undefined8 *)(this + 0x178) = 0;
  *(undefined8 *)(this + 0x180) = 0;
  *(undefined8 *)(this + 0x170) = 0;
  this[0x19] = (Background_Warp)0x0;
  *(undefined4 *)(this + 0x148) = 0;
                    /* try { // try from 00b1bc9c to 00c1bcaf has its CatchHandler @ 00b1c94c */
  Surface::SetSmoothing(this_00,true);
  uVar5 = GetApp();
                    /* try { // try from 00b1bcb0 to 00c1bcc7 has its CatchHandler @ 00b1c8c4 */
  FUN_010edbf8(&local_60,"game/warp_back.rttex",auStack_68);
  App::GetSmartFileName(local_58,uVar5,&local_60);
  Surface::LoadFile(this_00,local_58,0);
                    /* try { // try from 00b1bce8 to 00c1bcef has its CatchHandler @ 00b1c984 */
  if ((undefined8 *)(local_58[0] + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_58[0] + -8);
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
      operator_delete((undefined8 *)(local_58[0] + -0x18));
    }
  }
  if ((undefined8 *)(local_60 + -0x18) != &DAT_016128d0) {
                    /* catch() { ... } // from try @ 00b1b750 with catch @ 00b1bdd8 */
    piVar6 = (int *)(local_60 + -8);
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
      operator_delete((undefined8 *)(local_60 + -0x18));
    }
  }
  *(undefined4 *)(this + 0xd8) = 2;
  uVar5 = GetApp();
                    /* try { // try from 00b1bd1c to 00c1bd27 has its CatchHandler @ 00b1c954 */
                    /* try { // try from 00b1bd28 to 00c1bd37 has its CatchHandler @ 00b1c95c */
  FUN_010edbf8(&local_78,"game/stars.rttex",auStack_80);
                    /* try { // try from 00b1bd38 to 00c1cb7f has its CatchHandler @ 00b1ac98 */
  App::GetSmartFileName(&local_70,uVar5,&local_78);
  Surface::LoadFile((Surface *)this_01,&local_70,0);
  if ((undefined8 *)(local_70 + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_70 + -8);
    do {
      iVar1 = *piVar6;
                    /* catch() { ... } // from try @ 00b1b634 with catch @ 00b1be10
                       catch() { ... } // from try @ 00b1b68c with catch @ 00b1be10
                       catch() { ... } // from try @ 00b1b88c with catch @ 00b1be10
                       catch() { ... } // from try @ 00b1b8e8 with catch @ 00b1be10
                       catch() { ... } // from try @ 00b1baa8 with catch @ 00b1be10
                       catch() { ... } // from try @ 00b1bb04 with catch @ 00b1be10 */
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar6,0x10);
      if (bVar3) {
        *piVar6 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_70 + -0x18));
    }
  }
  if ((undefined8 *)(local_78 + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_78 + -8);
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
      operator_delete((undefined8 *)(local_78 + -0x18));
    }
  }
  SurfaceAnim::SetupAnim(this_01,4,4);
  *(undefined4 *)(this + 0x28) = 0x3f800000;
  *(undefined4 *)(this + 0x2c) = 0x3f800000;
  *(undefined4 *)(this + 0x1c) = 0x3f800000;
  if (lVar4 != local_48) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
  return;
}
