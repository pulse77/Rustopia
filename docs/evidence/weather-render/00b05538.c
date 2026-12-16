/* WARNING: Removing unreachable block (ram,0x00b05994) */
/* WARNING: Removing unreachable block (ram,0x00b05954) */
/* WARNING: Removing unreachable block (ram,0x00b05914) */
/* WARNING: Removing unreachable block (ram,0x00b058d4) */
/* WARNING: Removing unreachable block (ram,0x00b058f4) */
/* WARNING: Removing unreachable block (ram,0x00b05934) */
/* WARNING: Removing unreachable block (ram,0x00b05974) */
/* WARNING: Removing unreachable block (ram,0x00b059b4) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Snow::Background_Snow() */

void __thiscall Background_Snow::Background_Snow(Background_Snow *this)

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
  local_48 = ___stack_chk_guard;
  Background::Background((Background *)this);
                    /* catch() { ... } // from try @ 00b04e68 with catch @ 00b05568 */
  *(undefined8 *)(this + 0xa4) = 0;
                    /* catch() { ... } // from try @ 00b04fb0 with catch @ 00b05578 */
  *(undefined ***)this = &PTR__Background_Snow_0147ed30;
                    /* catch() { ... } // from try @ 00b04fc4 with catch @ 00b05580 */
  Surface::Surface((Surface *)(this + 0xb0));
  *(undefined8 *)(this + 0x128) = 0;
  *(undefined8 *)(this + 0x130) = 0;
  *(undefined8 *)(this + 0x120) = 0;
  this[0x19] = (Background_Snow)0x1;
  puVar5 = operator_new__(0x128);
  this_00 = (Surface *)(puVar5 + 1);
  *puVar5 = 3;
  Surface::Surface(this_00);
  Surface::Surface((Surface *)(puVar5 + 0xd));
  Surface::Surface((Surface *)(puVar5 + 0x19));
  *(Surface **)(this + 0x110) = this_00;
  *(undefined4 *)(puVar5 + 8) = 2;
  *(undefined4 *)(puVar5 + 0x14) = 2;
  *(undefined4 *)(puVar5 + 0x20) = 2;
  uVar6 = GetApp();
  FUN_010edbf8(&local_60,"game/snowy_hill.rttex",auStack_68);
  App::GetSmartFileName(local_58,uVar6,&local_60);
  Surface::LoadFile(this_00,local_58,0);
  if ((undefined8 *)(local_58[0] + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_58[0] + -8);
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
      operator_delete((undefined8 *)(local_58[0] + -0x18));
    }
  }
  if ((undefined8 *)(local_60 + -0x18) != &DAT_016128d0) {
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
                    /* try { // try from 00b0590c to 00c0591b has its CatchHandler @ 00b06828 */
      operator_delete((undefined8 *)(local_60 + -0x18));
    }
  }
  lVar8 = *(long *)(this + 0x110);
  uVar6 = GetApp();
  FUN_010edbf8(&local_78,"game/hills2.rttex",auStack_80);
  App::GetSmartFileName(&local_70,uVar6,&local_78);
  Surface::LoadFile((Surface *)(lVar8 + 0x60),&local_70,0);
  if ((undefined8 *)(local_70 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_70 + -8);
                    /* try { // try from 00b05808 to 00c0581b has its CatchHandler @ 00b067b4 */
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
                    /* try { // try from 00b0592c to 00c0593f has its CatchHandler @ 00b06860 */
      operator_delete((undefined8 *)(local_70 + -0x18));
    }
  }
  if ((undefined8 *)(local_78 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 00b05820 to 00c0583f has its CatchHandler @ 00b0662c */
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
                    /* try { // try from 00b05944 to 00c05973 has its CatchHandler @ 00b066fc */
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_78 + -0x18));
    }
  }
  lVar8 = *(long *)(this + 0x110);
  uVar6 = GetApp();
  FUN_010edbf8(&local_90,"game/hills1.rttex",auStack_98);
                    /* catch() { ... } // from try @ 00b05780 with catch @ 00b056d8
                       catch() { ... } // from try @ 00b058c8 with catch @ 00b056d8
                       catch() { ... } // from try @ 00b05974 with catch @ 00b056d8
                       catch() { ... } // from try @ 00b05ad0 with catch @ 00b056d8
                       catch() { ... } // from try @ 00b05bc0 with catch @ 00b056d8
                       catch() { ... } // from try @ 00b05c28 with catch @ 00b056d8
                       catch() { ... } // from try @ 00b05c44 with catch @ 00b056d8
                       catch() { ... } // from try @ 00b05d30 with catch @ 00b056d8
                       catch() { ... } // from try @ 00b05e80 with catch @ 00b056d8
                       catch() { ... } // from try @ 00b05f00 with catch @ 00b056d8
                       catch() { ... } // from try @ 00b06a28 with catch @ 00b056d8 */
  App::GetSmartFileName(&local_88,uVar6,&local_90);
  Surface::LoadFile((Surface *)(lVar8 + 0xc0),&local_88,0);
  if ((undefined8 *)(local_88 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_88 + -8);
                    /* try { // try from 00b05850 to 00c05863 has its CatchHandler @ 00b067c8 */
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
  *(undefined4 *)(this + 0xe8) = 2;
  uVar6 = GetApp();
                    /* try { // try from 00b05718 to 00c0572b has its CatchHandler @ 00b067a4 */
                    /* try { // try from 00b0572c to 00c0573f has its CatchHandler @ 00b065b4 */
  FUN_010edbf8(&local_a8,"game/snow_clouds1.rttex",auStack_b0);
  App::GetSmartFileName(&local_a0,uVar6,&local_a8);
  Surface::LoadFile((Surface *)(this + 0xb0),&local_a0,0);
                    /* try { // try from 00b05758 to 00c0576b has its CatchHandler @ 00b067ac */
  if ((undefined8 *)(local_a0 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 00b05890 to 00c058a3 has its CatchHandler @ 00b067d0 */
    piVar7 = (int *)(local_a0 + -8);
    do {
      iVar1 = *piVar7;
                    /* try { // try from 00b058a4 to 00c058c7 has its CatchHandler @ 00b067d8 */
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
                    /* try { // try from 00b0576c to 00c0577f has its CatchHandler @ 00b065f4 */
  if ((undefined8 *)(local_a8 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_a8 + -8);
    do {
      iVar1 = *piVar7;
                    /* try { // try from 00b058c8 to 00c058f7 has its CatchHandler @ 00b056d8 */
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar3) {
        *piVar7 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
                    /* try { // try from 00b059c4 to 00c059d7 has its CatchHandler @ 00b06868 */
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_a8 + -0x18));
    }
  }
  *(undefined4 *)(this + 0x28) = 0x3f800000;
  *(undefined4 *)(this + 0x2c) = 0x3f800000;
  *(undefined4 *)(this + 0x1c) = 0x3f800000;
                    /* try { // try from 00b05780 to 00c05807 has its CatchHandler @ 00b056d8 */
  uVar9 = RandomRangeFloat(0.0,1024.0);
  *(undefined4 *)(this + 0x118) = uVar9;
  if (lVar4 != local_48) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
  return;
}
