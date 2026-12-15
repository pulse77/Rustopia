/* WARNING: Removing unreachable block (ram,0x00b2bdf8) */
/* WARNING: Removing unreachable block (ram,0x00b2bdb8) */
/* WARNING: Removing unreachable block (ram,0x00b2bd78) */
/* WARNING: Removing unreachable block (ram,0x00b2bd98) */
/* WARNING: Removing unreachable block (ram,0x00b2bdd8) */
/* WARNING: Removing unreachable block (ram,0x00b2be18) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Haze::Background_Haze() */

void __thiscall Background_Haze::Background_Haze(Background_Haze *this)

{
  int iVar1;
  char cVar2;
  bool bVar3;
  long lVar4;
  undefined8 uVar5;
  int *piVar6;
  SurfaceAnim *this_00;
  undefined1 auStack_a8 [8];
  long local_a0;
  long local_98;
  undefined1 auStack_90 [8];
  long local_88;
  long local_80;
  undefined1 auStack_78 [8];
  long local_70;
  long local_68 [2];
  long local_58;

  lVar4 = ___stack_chk_guard;
  local_58 = ___stack_chk_guard;
  Background::Background((Background *)this);
  this_00 = (SurfaceAnim *)(this + 0xa8);
  *(undefined ***)this = &PTR__Background_Haze_0147f390;
  SurfaceAnim::SurfaceAnim(this_00);
  Surface::Surface((Surface *)(this + 0x120));
  Surface::Surface((Surface *)(this + 0x180));
  *(undefined8 *)(this + 0x1e8) = 0;
  *(undefined8 *)(this + 0x1f0) = 0;
  *(undefined8 *)(this + 0x1e0) = 0;
  this[0x19] = (Background_Haze)0x0;
  *(undefined4 *)(this + 0xe0) = 2;
  uVar5 = GetApp();
  FUN_010edbf8(&local_70,"game/haze.rttex",auStack_78);
  App::GetSmartFileName(local_68,uVar5,&local_70);
  Surface::LoadFile((Surface *)this_00,local_68,0);
  if ((undefined8 *)(local_68[0] + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_68[0] + -8);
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
      operator_delete((undefined8 *)(local_68[0] + -0x18));
    }
  }
  if ((undefined8 *)(local_70 + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_70 + -8);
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
      operator_delete((undefined8 *)(local_70 + -0x18));
    }
  }
  SurfaceAnim::SetupAnim(this_00,1,1);
  *(undefined4 *)(this + 0x118) = 1;
  this[0x11d] = (Background_Haze)0x0;
  this[0x11c] = (Background_Haze)0x0;
  *(undefined4 *)(this + 0x28) = 0x3f800000;
  *(undefined4 *)(this + 0x2c) = 0x3f800000;
  *(undefined4 *)(this + 0x1c) = 0x3f800000;
  *(undefined4 *)(this + 0x158) = 2;
  uVar5 = GetApp();
  FUN_010edbf8(&local_88,"game/city2_skyline.rttex",auStack_90);
  App::GetSmartFileName(&local_80,uVar5,&local_88);
  Surface::LoadFile((Surface *)(this + 0x120),&local_80,0);
  if ((undefined8 *)(local_80 + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_80 + -8);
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
      operator_delete((undefined8 *)(local_80 + -0x18));
    }
  }
  if ((undefined8 *)(local_88 + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_88 + -8);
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
                    /* try { // try from 00b2bdec to 00c2bdff has its CatchHandler @ 00b2c334 */
      operator_delete((undefined8 *)(local_88 + -0x18));
    }
  }
  *(undefined4 *)(this + 0x1b8) = 0;
  uVar5 = GetApp();
  FUN_010edbf8(&local_a0,"game/sunset.rttex",auStack_a8);
  App::GetSmartFileName(&local_98,uVar5,&local_a0);
  Surface::LoadFile((Surface *)(this + 0x180),&local_98,0);
  if ((undefined8 *)(local_98 + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_98 + -8);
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
                    /* try { // try from 00b2be10 to 00c2be4b has its CatchHandler @ 00b2bd70 */
      operator_delete((undefined8 *)(local_98 + -0x18));
    }
  }
  if ((undefined8 *)(local_a0 + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_a0 + -8);
    do {
      iVar1 = *piVar6;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar6,0x10);
      if (bVar3) {
        *piVar6 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
                    /* try { // try from 00b2bd70 to 00c2bdd7 has its CatchHandler @ 00b2bd70
                       catch() { ... } // from try @ 00b2bd70 with catch @ 00b2bd70
                       catch() { ... } // from try @ 00b2be10 with catch @ 00b2bd70
                       catch() { ... } // from try @ 00b2be7c with catch @ 00b2bd70
                       catch() { ... } // from try @ 00b2bf90 with catch @ 00b2bd70
                       catch() { ... } // from try @ 00b2c064 with catch @ 00b2bd70
                       catch() { ... } // from try @ 00b2c488 with catch @ 00b2bd70 */
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_a0 + -0x18));
    }
  }
  if (lVar4 != local_58) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
  return;
}
