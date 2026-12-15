/* WARNING: Removing unreachable block (ram,0x00b01dcc) */
/* WARNING: Removing unreachable block (ram,0x00b01d8c) */
/* WARNING: Removing unreachable block (ram,0x00b01d4c) */
/* WARNING: Removing unreachable block (ram,0x00b01d0c) */
/* WARNING: Removing unreachable block (ram,0x00b01ccc) */
/* WARNING: Removing unreachable block (ram,0x00b01c8c) */
/* WARNING: Removing unreachable block (ram,0x00b01cac) */
/* WARNING: Removing unreachable block (ram,0x00b01cec) */
/* WARNING: Removing unreachable block (ram,0x00b01d2c) */
/* WARNING: Removing unreachable block (ram,0x00b01d6c) */
/* WARNING: Removing unreachable block (ram,0x00b01dac) */
/* WARNING: Removing unreachable block (ram,0x00b01dec) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Mars::Background_Mars() */

void __thiscall Background_Mars::Background_Mars(Background_Mars *this)

{
  SurfaceAnim *this_00;
  int iVar1;
  char cVar2;
  bool bVar3;
  long lVar4;
  undefined8 uVar5;
  undefined8 *puVar6;
  int *piVar7;
  SurfaceAnim *this_01;
  Surface *pSVar8;
  long lVar9;
  undefined1 auStack_100 [8];
  long local_f8;
  long local_f0;
  undefined1 auStack_e8 [8];
  long local_e0;
  long local_d8;
  undefined1 auStack_d0 [8];
  long local_c8;
  long local_c0;
  undefined1 auStack_b8 [8];
  long local_b0;
  long local_a8;
  undefined1 auStack_a0 [8];
  long local_98;
  long local_90;
  undefined1 auStack_88 [8];
  long local_80;
  long local_78 [2];
  long local_68;

  lVar4 = ___stack_chk_guard;
                    /* try { // try from 00b01768 to 00c0177b has its CatchHandler @ 00b034fc */
                    /* try { // try from 00b0177c to 00c0178f has its CatchHandler @ 00b03500 */
                    /* try { // try from 00b01790 to 00c017a3 has its CatchHandler @ 00b03508 */
  local_68 = ___stack_chk_guard;
  Background::Background((Background *)this);
                    /* try { // try from 00b017a8 to 00c017d7 has its CatchHandler @ 00b031a4 */
  this_01 = (SurfaceAnim *)(this + 0xa0);
  *(undefined ***)this = &PTR__Background_Mars_0147eb70;
  SurfaceAnim::SurfaceAnim(this_01);
  this_00 = (SurfaceAnim *)(this + 0x110);
  SurfaceAnim::SurfaceAnim(this_00);
  pSVar8 = (Surface *)(this + 0x188);
  Surface::Surface(pSVar8);
  *(undefined8 *)(this + 0x1f0) = 0;
  *(undefined8 *)(this + 0x1f8) = 0;
  *(undefined8 *)(this + 0x1e8) = 0;
  this[0x19] = (Background_Mars)0x0;
  *(undefined4 *)(this + 0x1c0) = 0;
  Surface::SetSmoothing(pSVar8,true);
  uVar5 = GetApp();
                    /* try { // try from 00b017f8 to 00c0180b has its CatchHandler @ 00b03540 */
  FUN_010edbf8(&local_80,"game/mars_back.rttex",auStack_88);
                    /* try { // try from 00b01810 to 00c01873 has its CatchHandler @ 00b03400 */
  App::GetSmartFileName(local_78,uVar5,&local_80);
  Surface::LoadFile(pSVar8,local_78,0);
  if ((undefined8 *)(local_78[0] + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_78[0] + -8);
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
      operator_delete((undefined8 *)(local_78[0] + -0x18));
    }
  }
  if ((undefined8 *)(local_80 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_80 + -8);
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
      operator_delete((undefined8 *)(local_80 + -0x18));
    }
  }
  *(undefined4 *)(this + 0xd8) = 2;
  uVar5 = GetApp();
  FUN_010edbf8(&local_98,"game/moon.rttex",auStack_a0);
  App::GetSmartFileName(&local_90,uVar5,&local_98);
                    /* try { // try from 00b01890 to 00c0189b has its CatchHandler @ 00b0291c */
  Surface::LoadFile((Surface *)this_01,&local_90,0);
                    /* try { // try from 00b0189c to 00c018af has its CatchHandler @ 00b03544 */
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
  if ((undefined8 *)(local_98 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_98 + -8);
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
      operator_delete((undefined8 *)(local_98 + -0x18));
    }
  }
                    /* try { // try from 00b018b8 to 00c018cf has its CatchHandler @ 00b0354c */
  SurfaceAnim::SetupAnim(this_01,1,1);
  *(undefined4 *)(this + 0x148) = 2;
  uVar5 = GetApp();
  FUN_010edbf8(&local_b0,"game/stars.rttex",auStack_b8);
  App::GetSmartFileName(&local_a8,uVar5,&local_b0);
                    /* try { // try from 00b018f8 to 00c0190b has its CatchHandler @ 00b0291c */
  Surface::LoadFile((Surface *)this_00,&local_a8,0);
                    /* try { // try from 00b0190c to 00c0191f has its CatchHandler @ 00b035b4 */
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
                    /* try { // try from 00b01924 to 00c01943 has its CatchHandler @ 00b030fc */
  if ((undefined8 *)(local_b0 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_b0 + -8);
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
      operator_delete((undefined8 *)(local_b0 + -0x18));
    }
  }
  SurfaceAnim::SetupAnim(this_00,4,4);
  puVar6 = operator_new__(0x128);
  pSVar8 = (Surface *)(puVar6 + 1);
                    /* try { // try from 00b01944 to 00c01957 has its CatchHandler @ 00b035b8 */
  *puVar6 = 3;
  Surface::Surface(pSVar8);
  Surface::Surface((Surface *)(puVar6 + 0xd));
  Surface::Surface((Surface *)(puVar6 + 0x19));
  *(Surface **)(this + 0x180) = pSVar8;
  *(undefined4 *)(puVar6 + 8) = 2;
  *(undefined4 *)(puVar6 + 0x14) = 2;
                    /* try { // try from 00b01984 to 00c0198f has its CatchHandler @ 00b03778 */
  *(undefined4 *)(puVar6 + 0x20) = 2;
  uVar5 = GetApp();
  FUN_010edbf8(&local_c8,"game/hills3.rttex",auStack_d0);
  App::GetSmartFileName(&local_c0,uVar5,&local_c8);
                    /* try { // try from 00b019bc to 00c019eb has its CatchHandler @ 00b03680 */
  Surface::LoadFile(pSVar8,&local_c0,0);
  if ((undefined8 *)(local_c0 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_c0 + -8);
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
      operator_delete((undefined8 *)(local_c0 + -0x18));
    }
  }
  if ((undefined8 *)(local_c8 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_c8 + -8);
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
      operator_delete((undefined8 *)(local_c8 + -0x18));
    }
  }
  lVar9 = *(long *)(this + 0x180);
  uVar5 = GetApp();
                    /* try { // try from 00b019fc to 00c01a0f has its CatchHandler @ 00b0364c */
  FUN_010edbf8(&local_e0,"game/hills2.rttex",auStack_e8);
                    /* try { // try from 00b01a10 to 00c01a23 has its CatchHandler @ 00b03134 */
  App::GetSmartFileName(&local_d8,uVar5,&local_e0);
  Surface::LoadFile((Surface *)(lVar9 + 0x60),&local_d8,0);
  if ((undefined8 *)(local_d8 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_d8 + -8);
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
      operator_delete((undefined8 *)(local_d8 + -0x18));
    }
  }
                    /* try { // try from 00b01a34 to 00c01a6b has its CatchHandler @ 00b0291c */
  if ((undefined8 *)(local_e0 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_e0 + -8);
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
      operator_delete((undefined8 *)(local_e0 + -0x18));
    }
  }
  lVar9 = *(long *)(this + 0x180);
  uVar5 = GetApp();
  FUN_010edbf8(&local_f8,"game/hills1.rttex",auStack_100);
                    /* try { // try from 00b01a6c to 00c03087 has its CatchHandler @ 00b005cc */
  App::GetSmartFileName(&local_f0,uVar5,&local_f8);
  Surface::LoadFile((Surface *)(lVar9 + 0xc0),&local_f0,0);
  if ((undefined8 *)(local_f0 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_f0 + -8);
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
      operator_delete((undefined8 *)(local_f0 + -0x18));
    }
  }
  if ((undefined8 *)(local_f8 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_f8 + -8);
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
      operator_delete((undefined8 *)(local_f8 + -0x18));
    }
  }
  *(undefined4 *)(this + 0x28) = 0x3f800000;
  *(undefined4 *)(this + 0x2c) = 0x3f800000;
  *(undefined4 *)(this + 0x1c) = 0x3f800000;
  if (lVar4 != local_68) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
  return;
}
