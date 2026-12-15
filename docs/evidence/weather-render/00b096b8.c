/* WARNING: Removing unreachable block (ram,0x00b09b18) */
/* WARNING: Removing unreachable block (ram,0x00b09ad8) */
/* WARNING: Removing unreachable block (ram,0x00b09a98) */
/* WARNING: Removing unreachable block (ram,0x00b09a58) */
/* WARNING: Removing unreachable block (ram,0x00b09a78) */
/* WARNING: Removing unreachable block (ram,0x00b09ab8) */
/* WARNING: Removing unreachable block (ram,0x00b09af8) */
/* WARNING: Removing unreachable block (ram,0x00b09b38) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_GrowchHappy::Background_GrowchHappy() */

void __thiscall Background_GrowchHappy::Background_GrowchHappy(Background_GrowchHappy *this)

{
  int iVar1;
  char cVar2;
  bool bVar3;
  long lVar4;
  undefined8 *puVar5;
  undefined8 uVar6;
  int *piVar7;
  Surface *this_00;
  long lVar8;
  undefined4 uVar9;
  undefined1 auStack_b0 [8];
  long local_a8;
  long local_a0;
  undefined1 auStack_98 [8];
  long local_90;
  long local_88;
  undefined1 auStack_80 [8];
  long local_78;
  long local_70;
  undefined1 auStack_68 [8];
  long local_60;
  long local_58 [2];
  long local_48;

  lVar4 = ___stack_chk_guard;
                    /* try { // try from 00b096c8 to 00c096db has its CatchHandler @ 00b0a1f4 */
                    /* try { // try from 00b096dc to 00c096e7 has its CatchHandler @ 00b0a1fc */
  local_48 = ___stack_chk_guard;
  Background::Background((Background *)this);
  *(undefined8 *)(this + 0xa4) = 0;
                    /* try { // try from 00b096f8 to 00c09713 has its CatchHandler @ 00b0a0ac */
  *(undefined ***)this = &PTR__Background_GrowchHappy_0147ee10;
  Surface::Surface((Surface *)(this + 0xb0));
  *(undefined8 *)(this + 0x130) = 0;
  *(undefined8 *)(this + 0x138) = 0;
  *(undefined8 *)(this + 0x128) = 0;
                    /* try { // try from 00b09714 to 00c09727 has its CatchHandler @ 00b0a104 */
  this[0x19] = (Background_GrowchHappy)0x1;
  puVar5 = operator_new__(0x128);
  this_00 = (Surface *)(puVar5 + 1);
                    /* try { // try from 00b09728 to 00c0973b has its CatchHandler @ 00b0a020 */
  *puVar5 = 3;
  Surface::Surface(this_00);
                    /* try { // try from 00b0973c to 00c0974b has its CatchHandler @ 00b0a10c */
  Surface::Surface((Surface *)(puVar5 + 0xd));
                    /* try { // try from 00b0974c to 00c09757 has its CatchHandler @ 00b0a114 */
  Surface::Surface((Surface *)(puVar5 + 0x19));
  *(Surface **)(this + 0x110) = this_00;
  *(undefined4 *)(puVar5 + 8) = 2;
  *(undefined4 *)(puVar5 + 0x14) = 2;
  *(undefined4 *)(puVar5 + 0x20) = 2;
  uVar6 = GetApp();
                    /* try { // try from 00b09778 to 00c097b7 has its CatchHandler @ 00b0a020 */
  FUN_010edbf8(&local_60,"game/snowy_hill.rttex",auStack_68);
  App::GetSmartFileName(local_58,uVar6,&local_60);
  Surface::LoadFile(this_00,local_58,0);
  if ((undefined8 *)(local_58[0] + -0x18) != &DAT_016128d0) {
                    /* try { // try from 00b0993c to 00c0994f has its CatchHandler @ 00b0a28c */
    piVar7 = (int *)(local_58[0] + -8);
    do {
      iVar1 = *piVar7;
                    /* try { // try from 00b09950 to 00c09963 has its CatchHandler @ 00b0a294 */
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar3) {
        *piVar7 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_58[0] + -0x18));
    }
  }
  if ((undefined8 *)(local_60 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 00b09964 to 00c0997b has its CatchHandler @ 00b0a29c */
    piVar7 = (int *)(local_60 + -8);
    do {
      iVar1 = *piVar7;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar3) {
        *piVar7 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_60 + -0x18));
    }
  }
  lVar8 = *(long *)(this + 0x110);
  uVar6 = GetApp();
                    /* try { // try from 00b097e4 to 00c097f7 has its CatchHandler @ 00b0a15c */
  FUN_010edbf8(&local_78,"game/hills2.rttex",auStack_80);
                    /* try { // try from 00b097f8 to 00c09803 has its CatchHandler @ 00b0a164 */
  App::GetSmartFileName(&local_70,uVar6,&local_78);
                    /* try { // try from 00b09808 to 00c0981b has its CatchHandler @ 00b0a16c */
  Surface::LoadFile((Surface *)(lVar8 + 0x60),&local_70,0);
  if ((undefined8 *)(local_70 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_70 + -8);
    do {
      iVar1 = *piVar7;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar3) {
        *piVar7 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_70 + -0x18));
    }
  }
  if ((undefined8 *)(local_78 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 00b099a8 to 00c0a723 has its CatchHandler @ 00b095d0 */
    piVar7 = (int *)(local_78 + -8);
    do {
      iVar1 = *piVar7;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar3) {
        *piVar7 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_78 + -0x18));
    }
  }
  lVar8 = *(long *)(this + 0x110);
  uVar6 = GetApp();
                    /* try { // try from 00b0983c to 00c0987b has its CatchHandler @ 00b0a020 */
  FUN_010edbf8(&local_90,"game/hills1.rttex",auStack_98);
  App::GetSmartFileName(&local_88,uVar6,&local_90);
  Surface::LoadFile((Surface *)(lVar8 + 0xc0),&local_88,0);
  if ((undefined8 *)(local_88 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_88 + -8);
    do {
      iVar1 = *piVar7;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar3) {
        *piVar7 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_88 + -0x18));
    }
  }
                    /* try { // try from 00b0987c to 00c0988f has its CatchHandler @ 00b0a1b4 */
  if ((undefined8 *)(local_90 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_90 + -8);
    do {
      iVar1 = *piVar7;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar3) {
        *piVar7 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_90 + -0x18));
    }
  }
                    /* try { // try from 00b09890 to 00c0989f has its CatchHandler @ 00b0a1bc */
  *(undefined4 *)(this + 0xe8) = 2;
  uVar6 = GetApp();
  FUN_010edbf8(&local_a8,"game/snow_clouds1.rttex",auStack_b0);
                    /* try { // try from 00b098b0 to 00c098bb has its CatchHandler @ 00b0a020 */
                    /* try { // try from 00b098bc to 00c098df has its CatchHandler @ 00b0a0a0 */
  App::GetSmartFileName(&local_a0,uVar6,&local_a8);
  Surface::LoadFile((Surface *)(this + 0xb0),&local_a0,0);
  if ((undefined8 *)(local_a0 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_a0 + -8);
    do {
      iVar1 = *piVar7;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar3) {
        *piVar7 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_a0 + -0x18));
    }
  }
                    /* try { // try from 00b098e0 to 00c098f3 has its CatchHandler @ 00b0a234 */
  if ((undefined8 *)(local_a8 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_a8 + -8);
    do {
      iVar1 = *piVar7;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar3) {
        *piVar7 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_a8 + -0x18));
    }
  }
                    /* try { // try from 00b098f4 to 00c098ff has its CatchHandler @ 00b0a26c */
  uVar9 = RandomRangeFloat(0.0,1024.0);
                    /* try { // try from 00b09900 to 00c09913 has its CatchHandler @ 00b0a274 */
  *(undefined4 *)(this + 0x120) = uVar9;
  *(undefined8 *)(this + 0x118) = 0;
  *(undefined4 *)(this + 0x28) = 0x3f800000;
  *(undefined4 *)(this + 0x2c) = 0x3f800000;
  *(undefined4 *)(this + 0x1c) = 0x3f800000;
                    /* try { // try from 00b09914 to 00c09927 has its CatchHandler @ 00b0a27c */
  if (lVar4 != local_48) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
                    /* try { // try from 00b09928 to 00c0993b has its CatchHandler @ 00b0a284 */
  return;
}
