/* WARNING: Removing unreachable block (ram,0x00b04c60) */
/* WARNING: Removing unreachable block (ram,0x00b04c20) */
/* WARNING: Removing unreachable block (ram,0x00b04be0) */
/* WARNING: Removing unreachable block (ram,0x00b04bc0) */
/* WARNING: Removing unreachable block (ram,0x00b04c00) */
/* WARNING: Removing unreachable block (ram,0x00b04c40) */
/* WARNING: Removing unreachable block (ram,0x00b04c80) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Maw::Background_Maw() */

void __thiscall Background_Maw::Background_Maw(Background_Maw *this)

{
  int iVar1;
  char cVar2;
  bool bVar3;
  long lVar4;
  undefined8 uVar5;
  int *piVar6;
  undefined1 auStack_b0 [8];
  long local_a8;
  long local_a0;
  undefined1 auStack_98 [8];
  long local_90;
  undefined1 auStack_88 [8];
  long local_80;
  undefined1 auStack_78 [8];
  long local_70;
  undefined1 auStack_68 [8];
  long local_60;
  long local_58 [2];
  long local_48;

  lVar4 = ___stack_chk_guard;
  local_48 = ___stack_chk_guard;
  Background::Background((Background *)this);
  *(undefined ***)this = &PTR__Background_Maw_0147ec50;
  Surface::Surface((Surface *)(this + 0xa8));
  this[0x19] = (Background_Maw)0x0;
  *(undefined4 *)(this + 0xe0) = 0;
  uVar5 = GetApp();
  FUN_010edbf8(&local_60,"game/sky_twirl.rttex",auStack_68);
  App::GetSmartFileName(local_58,uVar5,&local_60);
  Surface::LoadFile((Surface *)(this + 0xa8),local_58,0);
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
                    /* try { // try from 00b04bd8 to 00c04c1b has its CatchHandler @ 00b05328 */
      operator_delete((undefined8 *)(local_58[0] + -0x18));
    }
  }
  if ((undefined8 *)(local_60 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 00b04ae8 to 00c04afb has its CatchHandler @ 00b053d0 */
    piVar6 = (int *)(local_60 + -8);
    do {
      iVar1 = *piVar6;
                    /* try { // try from 00b04afc to 00c04b0f has its CatchHandler @ 00b053d8 */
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
  *(undefined4 *)(this + 0x28) = 0x3f800000;
  *(undefined4 *)(this + 0x2c) = 0x3f800000;
  *(undefined4 *)(this + 0x1c) = 0x3f800000;
  FUN_010edbf8(&local_70,"",auStack_78);
  FUN_010edbf8(&local_80,"",auStack_88);
  FUN_010edbf8(&local_90,"",auStack_98);
  uVar5 = GetApp();
  FUN_010edbf8(&local_a8,"audio/wind_loop.wav",auStack_b0);
  App::GetSmartFileName(&local_a0,uVar5,&local_a8);
  LoopingSound::Init((LoopingSound *)(this + 0x40),&local_70,&local_80,&local_90,&local_a0,0);
  if ((undefined8 *)(local_a0 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 00b04b10 to 00c04b1b has its CatchHandler @ 00b053e0 */
    piVar6 = (int *)(local_a0 + -8);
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
      operator_delete((undefined8 *)(local_a0 + -0x18));
                    /* try { // try from 00b04c1c to 00c04c2f has its CatchHandler @ 00b05428 */
    }
  }
  if ((undefined8 *)(local_a8 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 00b04b34 to 00c04b8b has its CatchHandler @ 00b05328 */
    piVar6 = (int *)(local_a8 + -8);
    do {
      iVar1 = *piVar6;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar6,0x10);
      if (bVar3) {
        *piVar6 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
                    /* try { // try from 00b04c30 to 00c04c3b has its CatchHandler @ 00b05430 */
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_a8 + -0x18));
    }
  }
  if ((undefined8 *)(local_90 + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_90 + -8);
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
      operator_delete((undefined8 *)(local_90 + -0x18));
    }
  }
  if ((undefined8 *)(local_80 + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_80 + -8);
    do {
      iVar1 = *piVar6;
                    /* try { // try from 00b04b8c to 00c04b9f has its CatchHandler @ 00b05420 */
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
  if ((undefined8 *)(local_70 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 00b04ba4 to 00c04bc3 has its CatchHandler @ 00b0537c */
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
  (**(code **)(*(long *)this + 0x38))(0x3f800000,this);
                    /* catch() { ... } // from try @ 00b04fe0 with catch @ 00b04aa4 */
  if (lVar4 != local_48) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
  return;
}
