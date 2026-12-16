/* WARNING: Removing unreachable block (ram,0x00c0d2b0) */
/* WARNING: Removing unreachable block (ram,0x00c0d270) */
/* WARNING: Removing unreachable block (ram,0x00c0d230) */
/* WARNING: Removing unreachable block (ram,0x00c0d1f0) */
/* WARNING: Removing unreachable block (ram,0x00c0d1b0) */
/* WARNING: Removing unreachable block (ram,0x00c0d170) */
/* WARNING: Removing unreachable block (ram,0x00c0d130) */
/* WARNING: Removing unreachable block (ram,0x00c0d150) */
/* WARNING: Removing unreachable block (ram,0x00c0d190) */
/* WARNING: Removing unreachable block (ram,0x00c0d1d0) */
/* WARNING: Removing unreachable block (ram,0x00c0d210) */
/* WARNING: Removing unreachable block (ram,0x00c0d250) */
/* WARNING: Removing unreachable block (ram,0x00c0d290) */
/* WARNING: Removing unreachable block (ram,0x00c0d2d0) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Surgery::Background_Surgery() */

void __thiscall Background_Surgery::Background_Surgery(Background_Surgery *this)

{
  int iVar1;
  char cVar2;
  bool bVar3;
  long lVar4;
  Surface *pSVar5;
  undefined8 uVar6;
  Background_Clouds *pBVar7;
  undefined8 *puVar8;
  int *piVar9;
  long lVar10;
  long local_100;
  long local_f8;
  long local_f0;
  long local_e8;
  undefined1 auStack_e0 [8];
  long local_d8;
  undefined1 auStack_d0 [8];
  long local_c8;
  undefined1 auStack_c0 [8];
  long local_b8;
  long local_b0;
  undefined1 auStack_a8 [8];
  long local_a0;
  long local_98;
  undefined1 auStack_90 [8];
  undefined1 auStack_88 [8];
  undefined1 auStack_80 [8];
  undefined1 auStack_78 [16];
  long local_68;

  lVar4 = ___stack_chk_guard;
  local_68 = ___stack_chk_guard;
  Background::Background((Background *)this);
  *(undefined ***)this = &PTR__Background_Surgery_01488500;
  FUN_010edbf8(this + 0xd0,"game/su_hill2.rttex",auStack_78);
  FUN_010edbf8(this + 0xd8,"game/su_hill3.rttex",auStack_80);
  FUN_010edbf8(this + 0xe0,"game/su_skyline1.rttex",auStack_88);
  FUN_010edbf8(this + 0xe8,"game/su_skyline2.rttex",auStack_90);
  pSVar5 = operator_new(0x60);
  Surface::Surface(pSVar5);
  *(Surface **)(this + 0xa0) = pSVar5;
  *(undefined4 *)(pSVar5 + 0x38) = 2;
  uVar6 = GetApp();
  FUN_010edbf8(&local_a0,"game/su_skybg.rttex",auStack_a8);
  App::GetSmartFileName(&local_98,uVar6,&local_a0);
  Surface::LoadFile(pSVar5,&local_98,0);
  if ((undefined8 *)(local_98 + -0x18) != &DAT_016128d0) {
    piVar9 = (int *)(local_98 + -8);
    do {
      iVar1 = *piVar9;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
      if (bVar3) {
        *piVar9 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_98 + -0x18));
    }
  }
  if ((undefined8 *)(local_a0 + -0x18) != &DAT_016128d0) {
    piVar9 = (int *)(local_a0 + -8);
    do {
      iVar1 = *piVar9;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
      if (bVar3) {
        *piVar9 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_a0 + -0x18));
    }
  }
  pSVar5 = operator_new(0x60);
  Surface::Surface(pSVar5);
  *(Surface **)(this + 200) = pSVar5;
  *(undefined4 *)(pSVar5 + 0x38) = 2;
  uVar6 = GetApp();
  FUN_010edbf8(&local_b8,"game/su_hill1.rttex",auStack_c0);
  App::GetSmartFileName(&local_b0,uVar6,&local_b8);
  Surface::LoadFile(pSVar5,&local_b0,0);
  if ((undefined8 *)(local_b0 + -0x18) != &DAT_016128d0) {
    piVar9 = (int *)(local_b0 + -8);
                    /* catch() { ... } // from try @ 00c0ceb4 with catch @ 00c0cf8c */
    do {
      iVar1 = *piVar9;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
      if (bVar3) {
        *piVar9 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_b0 + -0x18));
    }
  }
  if ((undefined8 *)(local_b8 + -0x18) != &DAT_016128d0) {
    piVar9 = (int *)(local_b8 + -8);
    do {
      iVar1 = *piVar9;
                    /* catch() { ... } // from try @ 00c0ce9c with catch @ 00c0cfbc */
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
      if (bVar3) {
        *piVar9 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_b8 + -0x18));
    }
  }
  pBVar7 = operator_new(0x98);
  FUN_010edbf8(&local_c8,"game/cloud.rttex",auStack_d0);
  Background_Clouds::Background_Clouds(pBVar7,this,&local_c8,0,0);
  *(Background_Clouds **)(this + 0xa8) = pBVar7;
  if ((undefined8 *)(local_c8 + -0x18) != &DAT_016128d0) {
    piVar9 = (int *)(local_c8 + -8);
    do {
      iVar1 = *piVar9;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
      if (bVar3) {
        *piVar9 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_c8 + -0x18));
    }
  }
  pBVar7 = operator_new(0x98);
  FUN_010edbf8(&local_d8,"game/cloud.rttex",auStack_e0);
  Background_Clouds::Background_Clouds(pBVar7,this,&local_d8,0,0);
  *(Background_Clouds **)(this + 0xb0) = pBVar7;
  if ((undefined8 *)(local_d8 + -0x18) != &DAT_016128d0) {
    piVar9 = (int *)(local_d8 + -8);
    do {
      iVar1 = *piVar9;
                    /* catch() { ... } // from try @ 00c0cefc with catch @ 00c0d000 */
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
      if (bVar3) {
        *piVar9 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_d8 + -0x18));
    }
  }
  puVar8 = operator_new__(200);
  pSVar5 = (Surface *)(puVar8 + 1);
  *puVar8 = 2;
  Surface::Surface(pSVar5);
  Surface::Surface((Surface *)(puVar8 + 0xd));
  *(Surface **)(this + 0xb8) = pSVar5;
  *(undefined4 *)(puVar8 + 8) = 2;
  uVar6 = GetApp();
  FUN_010f1568(&local_f0,this + 0xe0);
  App::GetSmartFileName(&local_e8,uVar6,&local_f0);
  Surface::LoadFile(pSVar5,&local_e8,0);
                    /* try { // try from 00c0cda4 to 00d0ce9b has its CatchHandler @ 00c0cda4
                       catch() { ... } // from try @ 00c0cda4 with catch @ 00c0cda4
                       catch() { ... } // from try @ 00c0cf04 with catch @ 00c0cda4 */
  if ((undefined8 *)(local_e8 + -0x18) != &DAT_016128d0) {
    piVar9 = (int *)(local_e8 + -8);
    do {
      iVar1 = *piVar9;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
      if (bVar3) {
        *piVar9 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_e8 + -0x18));
    }
  }
  if ((undefined8 *)(local_f0 + -0x18) != &DAT_016128d0) {
    piVar9 = (int *)(local_f0 + -8);
    do {
      iVar1 = *piVar9;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
      if (bVar3) {
        *piVar9 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_f0 + -0x18));
    }
  }
  lVar10 = *(long *)(this + 0xb8);
  *(undefined4 *)(lVar10 + 0x98) = 2;
  uVar6 = GetApp();
  FUN_010f1568(&local_f0,this + 0xe8);
  App::GetSmartFileName(&local_e8,uVar6,&local_f0);
  Surface::LoadFile((Surface *)(lVar10 + 0x60),&local_e8,0);
  if ((undefined8 *)(local_e8 + -0x18) != &DAT_016128d0) {
    piVar9 = (int *)(local_e8 + -8);
    do {
      iVar1 = *piVar9;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
      if (bVar3) {
        *piVar9 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_e8 + -0x18));
    }
  }
  if ((undefined8 *)(local_f0 + -0x18) != &DAT_016128d0) {
    piVar9 = (int *)(local_f0 + -8);
    do {
      iVar1 = *piVar9;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
      if (bVar3) {
        *piVar9 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_f0 + -0x18));
    }
  }
  puVar8 = operator_new__(200);
  pSVar5 = (Surface *)(puVar8 + 1);
  *puVar8 = 2;
  Surface::Surface(pSVar5);
  Surface::Surface((Surface *)(puVar8 + 0xd));
  *(Surface **)(this + 0xc0) = pSVar5;
  *(undefined4 *)(puVar8 + 8) = 2;
  uVar6 = GetApp();
  FUN_010f1568(&local_100,this + 0xd0);
  App::GetSmartFileName(&local_f8,uVar6,&local_100);
  Surface::LoadFile(pSVar5,&local_f8,0);
  if ((undefined8 *)(local_f8 + -0x18) != &DAT_016128d0) {
    piVar9 = (int *)(local_f8 + -8);
    do {
      iVar1 = *piVar9;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
      if (bVar3) {
        *piVar9 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_f8 + -0x18));
    }
  }
                    /* try { // try from 00c0ce9c to 00d0cea3 has its CatchHandler @ 00c0cfbc */
  if ((undefined8 *)(local_100 + -0x18) != &DAT_016128d0) {
    piVar9 = (int *)(local_100 + -8);
    do {
      iVar1 = *piVar9;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
      if (bVar3) {
        *piVar9 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_100 + -0x18));
    }
  }
  lVar10 = *(long *)(this + 0xc0);
                    /* try { // try from 00c0ceb4 to 00d0cecb has its CatchHandler @ 00c0cf8c */
  *(undefined4 *)(lVar10 + 0x98) = 2;
  uVar6 = GetApp();
  FUN_010f1568(&local_100,this + 0xd8);
  App::GetSmartFileName(&local_f8,uVar6,&local_100);
  Surface::LoadFile((Surface *)(lVar10 + 0x60),&local_f8,0);
  if ((undefined8 *)(local_f8 + -0x18) != &DAT_016128d0) {
    piVar9 = (int *)(local_f8 + -8);
    do {
      iVar1 = *piVar9;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
      if (bVar3) {
        *piVar9 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_f8 + -0x18));
    }
  }
                    /* try { // try from 00c0cefc to 00d0cf03 has its CatchHandler @ 00c0d000 */
                    /* try { // try from 00c0cf04 to 00d0d037 has its CatchHandler @ 00c0cda4 */
  if ((undefined8 *)(local_100 + -0x18) != &DAT_016128d0) {
    piVar9 = (int *)(local_100 + -8);
    do {
      iVar1 = *piVar9;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
      if (bVar3) {
        *piVar9 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_100 + -0x18));
    }
  }
  if (lVar4 != local_68) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
  return;
}
