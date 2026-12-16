/* WARNING: Removing unreachable block (ram,0x00b00fb4) */
/* WARNING: Removing unreachable block (ram,0x00b00f74) */
/* WARNING: Removing unreachable block (ram,0x00b00f34) */
/* WARNING: Removing unreachable block (ram,0x00b00ef4) */
/* WARNING: Removing unreachable block (ram,0x00b00f14) */
/* WARNING: Removing unreachable block (ram,0x00b00f54) */
/* WARNING: Removing unreachable block (ram,0x00b00f94) */
/* WARNING: Removing unreachable block (ram,0x00b00fd4) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Harvest::Background_Harvest() */

void __thiscall Background_Harvest::Background_Harvest(Background_Harvest *this)

{
  int iVar1;
  char cVar2;
  bool bVar3;
  long lVar4;
  undefined8 uVar5;
  int *piVar6;
  undefined1 auStack_c0 [8];
  long local_b8;
  long local_b0;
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
                    /* try { // try from 00b00b98 to 00c00c23 has its CatchHandler @ 00b02968 */
  local_58 = ___stack_chk_guard;
  Background::Background((Background *)this);
  *(undefined ***)this = &PTR__Background_Harvest_0147eb00;
  Surface::Surface((Surface *)(this + 0xa0));
  Surface::Surface((Surface *)(this + 0x100));
  Surface::Surface((Surface *)(this + 0x160));
  Surface::Surface((Surface *)(this + 0x1c0));
  this[0x19] = (Background_Harvest)0x0;
  *(undefined4 *)(this + 0xd8) = 0;
  uVar5 = GetApp();
                    /* try { // try from 00b00c24 to 00c00c47 has its CatchHandler @ 00b02eb4 */
  FUN_010edbf8(&local_70,"game/sunset.rttex",auStack_78);
  App::GetSmartFileName(local_68,uVar5,&local_70);
  Surface::LoadFile((Surface *)(this + 0xa0),local_68,0);
  if ((undefined8 *)(local_68[0] + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_68[0] + -8);
    do {
                    /* try { // try from 00b00de4 to 00c00df7 has its CatchHandler @ 00b02f58 */
      iVar1 = *piVar6;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar6,0x10);
      if (bVar3) {
        *piVar6 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
                    /* try { // try from 00b00f00 to 00c00f43 has its CatchHandler @ 00b02c0c */
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_68[0] + -0x18));
    }
  }
  if ((undefined8 *)(local_70 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 00b00dfc to 00c00e07 has its CatchHandler @ 00b02f60 */
    piVar6 = (int *)(local_70 + -8);
    do {
                    /* try { // try from 00b00e08 to 00c00e1b has its CatchHandler @ 00b02f68 */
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
  *(undefined4 *)(this + 0x138) = 2;
  uVar5 = GetApp();
                    /* try { // try from 00b00c84 to 00c00caf has its CatchHandler @ 00b0291c */
  FUN_010edbf8(&local_88,"game/moon2.rttex",auStack_90);
  App::GetSmartFileName(&local_80,uVar5,&local_88);
                    /* try { // try from 00b00cb0 to 00c00cc3 has its CatchHandler @ 00b02f0c */
  Surface::LoadFile((Surface *)(this + 0x100),&local_80,0);
  if ((undefined8 *)(local_80 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 00b00e1c to 00c00e27 has its CatchHandler @ 00b02f70 */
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
                    /* try { // try from 00b00cc8 to 00c00cf7 has its CatchHandler @ 00b02bd4 */
  if ((undefined8 *)(local_88 + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_88 + -8);
    do {
      iVar1 = *piVar6;
                    /* try { // try from 00b00e58 to 00c00e6b has its CatchHandler @ 00b02fc8 */
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar6,0x10);
      if (bVar3) {
        *piVar6 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
                    /* try { // try from 00b00f68 to 00c00f7b has its CatchHandler @ 00b03010 */
      operator_delete((undefined8 *)(local_88 + -0x18));
    }
  }
  *(undefined4 *)(this + 0x198) = 2;
  uVar5 = GetApp();
  FUN_010edbf8(&local_a0,"game/field_back.rttex",auStack_a8);
                    /* try { // try from 00b00d08 to 00c00d8b has its CatchHandler @ 00b0291c */
  App::GetSmartFileName(&local_98,uVar5,&local_a0);
  Surface::LoadFile((Surface *)(this + 0x160),&local_98,0);
  if ((undefined8 *)(local_98 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 00b00e6c to 00c00e7f has its CatchHandler @ 00b02fcc */
    piVar6 = (int *)(local_98 + -8);
    do {
      iVar1 = *piVar6;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar6,0x10);
      if (bVar3) {
        *piVar6 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
                    /* try { // try from 00b00e80 to 00c00e93 has its CatchHandler @ 00b02fd4 */
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
                    /* try { // try from 00b00f8c to 00c00fa3 has its CatchHandler @ 00b03018 */
      operator_delete((undefined8 *)(local_98 + -0x18));
    }
  }
  if ((undefined8 *)(local_a0 + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_a0 + -8);
    do {
                    /* try { // try from 00b00e98 to 00c00ec7 has its CatchHandler @ 00b02af4 */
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
    }
  }
  *(undefined4 *)(this + 0x1f8) = 2;
  uVar5 = GetApp();
  FUN_010edbf8(&local_b8,"game/field_front.rttex",auStack_c0);
  App::GetSmartFileName(&local_b0,uVar5,&local_b8);
  Surface::LoadFile((Surface *)(this + 0x1c0),&local_b0,0);
                    /* try { // try from 00b00d8c to 00c00d9f has its CatchHandler @ 00b02f10 */
  if ((undefined8 *)(local_b0 + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_b0 + -8);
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
                    /* try { // try from 00b00fcc to 00c00fdf has its CatchHandler @ 00b0291c */
      operator_delete((undefined8 *)(local_b0 + -0x18));
    }
  }
  if ((undefined8 *)(local_b8 + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_b8 + -8);
    do {
      iVar1 = *piVar6;
                    /* try { // try from 00b00ee8 to 00c00efb has its CatchHandler @ 00b0300c */
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar6,0x10);
      if (bVar3) {
        *piVar6 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
                    /* try { // try from 00b00fe0 to 00c00ff3 has its CatchHandler @ 00b03060 */
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_b8 + -0x18));
    }
  }
                    /* try { // try from 00b00da0 to 00c00dab has its CatchHandler @ 00b02f14 */
  *(undefined4 *)(this + 0x28) = 0x3f800000;
  *(undefined4 *)(this + 0x2c) = 0x3f800000;
  *(undefined4 *)(this + 0x1c) = 0x3f800000;
  if (lVar4 != local_58) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
                    /* try { // try from 00b00dbc to 00c00dcf has its CatchHandler @ 00b02f4c */
                    /* try { // try from 00b00dd0 to 00c00de3 has its CatchHandler @ 00b02f50 */
  return;
}
