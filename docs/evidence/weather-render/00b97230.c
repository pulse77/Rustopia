/* WARNING: Removing unreachable block (ram,0x00b978a0) */
/* WARNING: Removing unreachable block (ram,0x00b97860) */
/* WARNING: Removing unreachable block (ram,0x00b97820) */
/* WARNING: Removing unreachable block (ram,0x00b977e0) */
/* WARNING: Removing unreachable block (ram,0x00b977a0) */
/* WARNING: Removing unreachable block (ram,0x00b97760) */
/* WARNING: Removing unreachable block (ram,0x00b97780) */
/* WARNING: Removing unreachable block (ram,0x00b977c0) */
/* WARNING: Removing unreachable block (ram,0x00b97800) */
/* WARNING: Removing unreachable block (ram,0x00b97840) */
/* WARNING: Removing unreachable block (ram,0x00b97880) */
/* WARNING: Removing unreachable block (ram,0x00b978c0) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Pagoda::Background_Pagoda(int) */

void __thiscall Background_Pagoda::Background_Pagoda(Background_Pagoda *this,int param_1)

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
                    /* catch() { ... } // from try @ 00b96bec with catch @ 00b9725c */
                    /* catch() { ... } // from try @ 00b96c00 with catch @ 00b97260 */
  local_68 = ___stack_chk_guard;
  Background::Background((Background *)this);
  this_01 = (SurfaceAnim *)(this + 0xa0);
  *(undefined ***)this = &PTR__Background_Pagoda_0147f5d0;
  SurfaceAnim::SurfaceAnim(this_01);
  this_00 = (SurfaceAnim *)(this + 0x110);
  SurfaceAnim::SurfaceAnim(this_00);
  pSVar8 = (Surface *)(this + 0x188);
  Surface::Surface(pSVar8);
                    /* catch() { ... } // from try @ 00b96c58 with catch @ 00b972a0 */
  *(undefined8 *)(this + 0x1f0) = 0;
  *(undefined8 *)(this + 0x1f8) = 0;
                    /* catch() { ... } // from try @ 00b96c6c with catch @ 00b972a4 */
  *(undefined8 *)(this + 0x1e8) = 0;
  *(int *)(this + 0x9c) = param_1;
  this[0x19] = (Background_Pagoda)0x0;
  *(undefined4 *)(this + 0x1c0) = 0;
  Surface::SetSmoothing(pSVar8,true);
  uVar5 = GetApp();
  FUN_010edbf8(&local_80,"game/sky_pg.rttex",auStack_88);
                    /* catch() { ... } // from try @ 00b96cf4 with catch @ 00b972e4 */
  App::GetSmartFileName(local_78,uVar5,&local_80);
                    /* catch() { ... } // from try @ 00b96d00 with catch @ 00b972ec */
  Surface::LoadFile(pSVar8,local_78,0);
  if ((undefined8 *)(local_78[0] + -0x18) != &DAT_016128d0) {
                    /* try { // try from 00b975b0 to 00c97617 has its CatchHandler @ 00b97484 */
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
                    /* try { // try from 00b97770 to 00c97f6b has its CatchHandler @ 00b97770
                       catch() { ... } // from try @ 00b97770 with catch @ 00b97770
                       catch() { ... } // from try @ 00b985f0 with catch @ 00b97770
                       catch() { ... } // from try @ 00b986b8 with catch @ 00b97770 */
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
                    /* catch() { ... } // from try @ 00b96e14 with catch @ 00b97344 */
  FUN_010edbf8(&local_98,"game/moon.rttex",auStack_a0);
                    /* catch() { ... } // from try @ 00b96e28 with catch @ 00b97348 */
  App::GetSmartFileName(&local_90,uVar5,&local_98);
  Surface::LoadFile((Surface *)this_01,&local_90,0);
  if ((undefined8 *)(local_90 + -0x18) != &DAT_016128d0) {
                    /* catch() { ... } // from try @ 00b97510 with catch @ 00b975f8 */
    piVar7 = (int *)(local_90 + -8);
    do {
      iVar1 = *piVar7;
                    /* catch() { ... } // from try @ 00b974c4 with catch @ 00b97610 */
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
                    /* catch() { ... } // from try @ 00b96da8 with catch @ 00b97388 */
                    /* catch() { ... } // from try @ 00b96dbc with catch @ 00b9738c */
  SurfaceAnim::SetupAnim(this_01,1,1);
  *(undefined4 *)(this + 0x148) = 2;
  uVar5 = GetApp();
  FUN_010edbf8(&local_b0,"game/stars.rttex",auStack_b8);
  App::GetSmartFileName(&local_a8,uVar5,&local_b0);
                    /* catch() { ... } // from try @ 00b96edc with catch @ 00b973cc */
                    /* catch() { ... } // from try @ 00b96ef0 with catch @ 00b973d4 */
  Surface::LoadFile((Surface *)this_00,&local_a8,0);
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
  *puVar6 = 3;
  Surface::Surface(pSVar8);
  Surface::Surface((Surface *)(puVar6 + 0xd));
  Surface::Surface((Surface *)(puVar6 + 0x19));
  *(Surface **)(this + 0x180) = pSVar8;
  *(undefined4 *)(puVar6 + 8) = 2;
  *(undefined4 *)(puVar6 + 0x14) = 2;
  *(undefined4 *)(puVar6 + 0x20) = 2;
  uVar5 = GetApp();
  FUN_010edbf8(&local_c8,"game/hills3_pg.rttex",auStack_d0);
                    /* catch() { ... } // from try @ 00b975b0 with catch @ 00b97484 */
  App::GetSmartFileName(&local_c0,uVar5,&local_c8);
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
                    /* try { // try from 00b974c4 to 00c974ef has its CatchHandler @ 00b97610 */
  FUN_010edbf8(&local_e0,"game/hills2_pg.rttex",auStack_e8);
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
                    /* try { // try from 00b97510 to 00c975af has its CatchHandler @ 00b975f8 */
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
  FUN_010edbf8(&local_f8,"game/hills1_pg.rttex",auStack_100);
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
