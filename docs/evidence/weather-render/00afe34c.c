/* WARNING: Removing unreachable block (ram,0x00afe898) */
/* WARNING: Removing unreachable block (ram,0x00afe858) */
/* WARNING: Removing unreachable block (ram,0x00afe818) */
/* WARNING: Removing unreachable block (ram,0x00afe7d8) */
/* WARNING: Removing unreachable block (ram,0x00afe798) */
/* WARNING: Removing unreachable block (ram,0x00afe7b8) */
/* WARNING: Removing unreachable block (ram,0x00afe7f8) */
/* WARNING: Removing unreachable block (ram,0x00afe838) */
/* WARNING: Removing unreachable block (ram,0x00afe878) */
/* WARNING: Removing unreachable block (ram,0x00afe8b8) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Desert::Background_Desert() */

void __thiscall Background_Desert::Background_Desert(Background_Desert *this)

{
  int iVar1;
  char cVar2;
  bool bVar3;
  long lVar4;
  undefined8 uVar5;
  undefined8 *puVar6;
  int *piVar7;
  SurfaceAnim *this_00;
  Surface *this_01;
  long lVar8;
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
                    /* try { // try from 00afe358 to 00bfe363 has its CatchHandler @ 00aff264 */
  local_68 = ___stack_chk_guard;
  Background::Background((Background *)this);
                    /* try { // try from 00afe390 to 00bfe3bf has its CatchHandler @ 00afe3c4 */
  this_00 = (SurfaceAnim *)(this + 0xa0);
  *(undefined ***)this = &PTR__Background_Desert_0147ea20;
  SurfaceAnim::SurfaceAnim(this_00);
  SurfaceAnim::SurfaceAnim((SurfaceAnim *)(this + 0x110));
  Surface::Surface((Surface *)(this + 0x188));
  this[0x19] = (Background_Desert)0x0;
  *(undefined4 *)(this + 0x148) = 0;
  uVar5 = GetApp();
                    /* catch() { ... } // from try @ 00afe390 with catch @ 00afe3c4 */
                    /* catch() { ... } // from try @ 00afbcd0 with catch @ 00afe3c8 */
                    /* catch() { ... } // from try @ 00afbd54 with catch @ 00afe3d0 */
                    /* catch() { ... } // from try @ 00afbd6c with catch @ 00afe3d8 */
  FUN_010edbf8(&local_80,"game/desert_sky.rttex",auStack_88);
                    /* catch() { ... } // from try @ 00afbd78 with catch @ 00afe3e0 */
                    /* catch() { ... } // from try @ 00afbd8c with catch @ 00afe3e8 */
  App::GetSmartFileName(local_78,uVar5,&local_80);
  Surface::LoadFile((Surface *)(this + 0x110),local_78,0);
  if ((undefined8 *)(local_78[0] + -0x18) != &DAT_016128d0) {
                    /* catch() { ... } // from try @ 00afc288 with catch @ 00afe638 */
    piVar7 = (int *)(local_78[0] + -8);
    do {
                    /* catch() { ... } // from try @ 00afc2c0 with catch @ 00afe640 */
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
                    /* try { // try from 00afe664 to 00bfe66f has its CatchHandler @ 00aff270 */
      iVar1 = *piVar7;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar3) {
        *piVar7 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
                    /* catch() { ... } // from try @ 00afb3e4 with catch @ 00afe7c4 */
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_80 + -0x18));
    }
  }
  *(undefined4 *)(this + 0xd8) = 2;
  uVar5 = GetApp();
                    /* catch() { ... } // from try @ 00afbe10 with catch @ 00afe430 */
                    /* catch() { ... } // from try @ 00afbe48 with catch @ 00afe438 */
  FUN_010edbf8(&local_98,"game/sun.rttex",auStack_a0);
  App::GetSmartFileName(&local_90,uVar5,&local_98);
                    /* try { // try from 00afe45c to 00bfe467 has its CatchHandler @ 00aff268 */
  Surface::LoadFile((Surface *)this_00,&local_90,0);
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
                    /* try { // try from 00afe7e8 to 00bfe7f3 has its CatchHandler @ 00aff274 */
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_90 + -0x18));
    }
  }
  if ((undefined8 *)(local_98 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 00afe69c to 00bfe6cb has its CatchHandler @ 00afe6d0 */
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
                    /* try { // try from 00afe494 to 00bfe4c3 has its CatchHandler @ 00afe4c8 */
  SurfaceAnim::SetupAnim(this_00,1,1);
  puVar6 = operator_new__(200);
  this_01 = (Surface *)(puVar6 + 1);
  *puVar6 = 2;
  Surface::Surface(this_01);
  Surface::Surface((Surface *)(puVar6 + 0xd));
                    /* catch() { ... } // from try @ 00afe494 with catch @ 00afe4c8 */
                    /* catch() { ... } // from try @ 00afbf0c with catch @ 00afe4cc */
  *(Surface **)(this + 0x180) = this_01;
  *(undefined4 *)(puVar6 + 8) = 2;
                    /* catch() { ... } // from try @ 00afbf90 with catch @ 00afe4d4 */
  *(undefined4 *)(puVar6 + 0x14) = 2;
  uVar5 = GetApp();
                    /* catch() { ... } // from try @ 00afbfa8 with catch @ 00afe4dc */
                    /* catch() { ... } // from try @ 00afbfb4 with catch @ 00afe4e4 */
                    /* catch() { ... } // from try @ 00afbfc8 with catch @ 00afe4ec */
  FUN_010edbf8(&local_b0,"game/desert_hills2.rttex",auStack_b8);
  App::GetSmartFileName(&local_a8,uVar5,&local_b0);
  Surface::LoadFile(this_01,&local_a8,0);
  if ((undefined8 *)(local_a8 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_a8 + -8);
                    /* try { // try from 00afe6cc to 00bfe7e7 has its CatchHandler @ 00afa53c */
    do {
                    /* catch() { ... } // from try @ 00afe69c with catch @ 00afe6d0 */
      iVar1 = *piVar7;
                    /* catch() { ... } // from try @ 00afc384 with catch @ 00afe6d4 */
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar3) {
        *piVar7 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
                    /* catch() { ... } // from try @ 00afc474 with catch @ 00afe6dc */
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_a8 + -0x18));
    }
  }
  if ((undefined8 *)(local_b0 + -0x18) != &DAT_016128d0) {
                    /* catch() { ... } // from try @ 00afc488 with catch @ 00afe6e8 */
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
                    /* catch() { ... } // from try @ 00afe820 with catch @ 00afe854 */
    }
  }
                    /* catch() { ... } // from try @ 00afc04c with catch @ 00afe534 */
  lVar8 = *(long *)(this + 0x180);
  uVar5 = GetApp();
                    /* catch() { ... } // from try @ 00afc084 with catch @ 00afe53c */
  FUN_010edbf8(&local_c8,"game/desert_hills.rttex",auStack_d0);
                    /* try { // try from 00afe560 to 00bfe56b has its CatchHandler @ 00aff26c */
  App::GetSmartFileName(&local_c0,uVar5,&local_c8);
  Surface::LoadFile((Surface *)(lVar8 + 0x60),&local_c0,0);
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
                    /* catch() { ... } // from try @ 00afa9f0 with catch @ 00afe724 */
    } while (cVar2 != '\0');
                    /* catch() { ... } // from try @ 00afb6d8 with catch @ 00afe868 */
    if (iVar1 < 1) {
                    /* catch() { ... } // from try @ 00afb4f4 with catch @ 00afe870 */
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
                    /* try { // try from 00afe598 to 00bfe5c7 has its CatchHandler @ 00afe5cc */
  *(undefined4 *)(this + 0x1c0) = 2;
  uVar5 = GetApp();
  FUN_010edbf8(&local_e0,"game/desert_wobbly.rttex",auStack_e8);
  App::GetSmartFileName(&local_d8,uVar5,&local_e0);
                    /* catch() { ... } // from try @ 00afe598 with catch @ 00afe5cc */
                    /* catch() { ... } // from try @ 00afc148 with catch @ 00afe5d0 */
  Surface::LoadFile((Surface *)(this + 0x188),&local_d8,0);
                    /* catch() { ... } // from try @ 00afc1cc with catch @ 00afe5d8 */
                    /* catch() { ... } // from try @ 00afc1e4 with catch @ 00afe5e0 */
  if ((undefined8 *)(local_d8 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_d8 + -8);
                    /* catch() { ... } // from try @ 00afb2c4 with catch @ 00afe75c */
    do {
      iVar1 = *piVar7;
                    /* catch() { ... } // from try @ 00afb2d8 with catch @ 00afe764 */
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar3) {
        *piVar7 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
                    /* catch() { ... } // from try @ 00afb2f0 with catch @ 00afe76c */
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_d8 + -0x18));
    }
  }
                    /* catch() { ... } // from try @ 00afc1f0 with catch @ 00afe5e8 */
                    /* catch() { ... } // from try @ 00afc204 with catch @ 00afe5f0 */
  if ((undefined8 *)(local_e0 + -0x18) != &DAT_016128d0) {
                    /* catch() { ... } // from try @ 00afb2f8 with catch @ 00afe774 */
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
                    /* catch() { ... } // from try @ 00afb704 with catch @ 00afe8c8 */
    if (iVar1 < 1) {
                    /* catch() { ... } // from try @ 00afb70c with catch @ 00afe8d0 */
      operator_delete((undefined8 *)(local_e0 + -0x18));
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
