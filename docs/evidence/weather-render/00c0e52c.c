/* WARNING: Removing unreachable block (ram,0x00c0e9a8) */
/* WARNING: Removing unreachable block (ram,0x00c0e968) */
/* WARNING: Removing unreachable block (ram,0x00c0e928) */
/* WARNING: Removing unreachable block (ram,0x00c0e8e8) */
/* WARNING: Removing unreachable block (ram,0x00c0e908) */
/* WARNING: Removing unreachable block (ram,0x00c0e948) */
/* WARNING: Removing unreachable block (ram,0x00c0e988) */
/* WARNING: Removing unreachable block (ram,0x00c0e9c8) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Bountiful::Background_Bountiful() */

void __thiscall Background_Bountiful::Background_Bountiful(Background_Bountiful *this)

{
  int iVar1;
  char cVar2;
  bool bVar3;
  long lVar4;
  undefined8 *puVar5;
  undefined8 uVar6;
  Background_Clouds *pBVar7;
  int *piVar8;
  SurfaceAnim *this_00;
  Surface *this_01;
  long lVar9;
  undefined1 auStack_c8 [8];
  long local_c0;
  undefined1 auStack_b8 [8];
  long local_b0;
  long local_a8;
  undefined1 auStack_a0 [8];
  long local_98;
  long local_90;
  undefined1 auStack_88 [8];
  long local_80;
  long local_78;
  undefined1 auStack_70 [8];
  long local_68 [2];
  long local_58;

  lVar4 = ___stack_chk_guard;
  local_58 = ___stack_chk_guard;
  Background::Background((Background *)this);
  this_00 = (SurfaceAnim *)(this + 0xa8);
  *(undefined ***)this = &PTR__Background_Bountiful_01488570;
  SurfaceAnim::SurfaceAnim(this_00);
  this[0x19] = (Background_Bountiful)0x0;
  this[0x9c] = (Background_Bountiful)0x0;
  *(undefined4 *)(this + 0xe0) = 2;
  FUN_010edbf8(local_68,"game/sun.rttex",auStack_70);
  Surface::LoadFile((Surface *)this_00,local_68,1);
  if ((undefined8 *)(local_68[0] + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_68[0] + -8);
    do {
      iVar1 = *piVar8;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar3) {
        *piVar8 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_68[0] + -0x18));
    }
  }
  SurfaceAnim::SetupAnim(this_00,1,1);
  puVar5 = operator_new__(0x128);
  this_01 = (Surface *)(puVar5 + 1);
  *puVar5 = 3;
  Surface::Surface(this_01);
  Surface::Surface((Surface *)(puVar5 + 0xd));
  Surface::Surface((Surface *)(puVar5 + 0x19));
  *(Surface **)(this + 0x118) = this_01;
  *(undefined4 *)(puVar5 + 8) = 2;
  *(undefined4 *)(puVar5 + 0x14) = 2;
  *(undefined4 *)(puVar5 + 0x20) = 2;
  uVar6 = GetApp();
  FUN_010edbf8(&local_80,"game/b_hills3.rttex",auStack_88);
  App::GetSmartFileName(&local_78,uVar6,&local_80);
  Surface::LoadFile(this_01,&local_78,0);
  if ((undefined8 *)(local_78 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_78 + -8);
    do {
      iVar1 = *piVar8;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar3) {
        *piVar8 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_78 + -0x18));
    }
  }
  if ((undefined8 *)(local_80 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_80 + -8);
    do {
      iVar1 = *piVar8;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar3) {
        *piVar8 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_80 + -0x18));
    }
  }
  lVar9 = *(long *)(this + 0x118);
  uVar6 = GetApp();
  FUN_010edbf8(&local_98,"game/b_hills2.rttex",auStack_a0);
  App::GetSmartFileName(&local_90,uVar6,&local_98);
  Surface::LoadFile((Surface *)(lVar9 + 0x60),&local_90,0);
  if ((undefined8 *)(local_90 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_90 + -8);
    do {
      iVar1 = *piVar8;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar3) {
        *piVar8 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_90 + -0x18));
    }
  }
                    /* try { // try from 00c0e6dc to 00d0e72f has its CatchHandler @ 00c0e6dc
                       catch() { ... } // from try @ 00c0e6dc with catch @ 00c0e6dc
                       catch() { ... } // from try @ 00c0e734 with catch @ 00c0e6dc
                       catch() { ... } // from try @ 00c0e8dc with catch @ 00c0e6dc */
  if ((undefined8 *)(local_98 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_98 + -8);
    do {
      iVar1 = *piVar8;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar3) {
        *piVar8 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_98 + -0x18));
    }
  }
  lVar9 = *(long *)(this + 0x118);
  uVar6 = GetApp();
  FUN_010edbf8(&local_b0,"game/b_hills1.rttex",auStack_b8);
  App::GetSmartFileName(&local_a8,uVar6,&local_b0);
  Surface::LoadFile((Surface *)(lVar9 + 0xc0),&local_a8,0);
                    /* try { // try from 00c0e730 to 00d0e733 has its CatchHandler @ 00c0eab8 */
  if ((undefined8 *)(local_a8 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_a8 + -8);
    do {
      iVar1 = *piVar8;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar3) {
        *piVar8 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_a8 + -0x18));
    }
  }
                    /* try { // try from 00c0e734 to 00d0e753 has its CatchHandler @ 00c0e6dc */
  if ((undefined8 *)(local_b0 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_b0 + -8);
    do {
      iVar1 = *piVar8;
                    /* try { // try from 00c0e8b8 to 00d0e8db has its CatchHandler @ 00c0ea48 */
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar3) {
        *piVar8 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_b0 + -0x18));
    }
  }
  *(undefined8 *)(this + 0x28) = 0x3f8000003f800000;
  pBVar7 = operator_new(0x98);
                    /* try { // try from 00c0e754 to 00d0e763 has its CatchHandler @ 00c0eacc */
                    /* try { // try from 00c0e764 to 00d0e773 has its CatchHandler @ 00c0ead4 */
  FUN_010edbf8(&local_c0,"game/cloud.rttex",auStack_c8);
  Background_Clouds::Background_Clouds(pBVar7,this,&local_c0,0,0);
  *(Background_Clouds **)(this + 0xa0) = pBVar7;
  if ((undefined8 *)(local_c0 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_c0 + -8);
    do {
      iVar1 = *piVar8;
                    /* try { // try from 00c0e8dc to 00d0ebc3 has its CatchHandler @ 00c0e6dc */
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar3) {
        *piVar8 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_c0 + -0x18));
    }
  }
  *(undefined4 *)(this + 0x1c) = 0x3f800000;
  if (lVar4 != local_58) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
                    /* try { // try from 00c0e7ac to 00d0e8a7 has its CatchHandler @ 00c0ea40 */
  return;
}
