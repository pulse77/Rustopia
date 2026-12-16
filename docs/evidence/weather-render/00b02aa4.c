/* WARNING: Removing unreachable block (ram,0x00b03320) */
/* WARNING: Removing unreachable block (ram,0x00b032e0) */
/* WARNING: Removing unreachable block (ram,0x00b032a0) */
/* WARNING: Removing unreachable block (ram,0x00b03260) */
/* WARNING: Removing unreachable block (ram,0x00b03220) */
/* WARNING: Removing unreachable block (ram,0x00b031e0) */
/* WARNING: Removing unreachable block (ram,0x00b031a0) */
/* WARNING: Removing unreachable block (ram,0x00b03160) */
/* WARNING: Removing unreachable block (ram,0x00b03180) */
/* WARNING: Removing unreachable block (ram,0x00b031c0) */
/* WARNING: Removing unreachable block (ram,0x00b03200) */
/* WARNING: Removing unreachable block (ram,0x00b03240) */
/* WARNING: Removing unreachable block (ram,0x00b03280) */
/* WARNING: Removing unreachable block (ram,0x00b032c0) */
/* WARNING: Removing unreachable block (ram,0x00b03300) */
/* WARNING: Removing unreachable block (ram,0x00b03340) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Spooky::Background_Spooky() */

void __thiscall Background_Spooky::Background_Spooky(Background_Spooky *this)

{
  int iVar1;
  char cVar2;
  bool bVar3;
  undefined8 uVar4;
  undefined8 *puVar5;
  int *piVar6;
  Surface *this_00;
  long lVar7;
  undefined4 uVar8;
  undefined1 auStack_140 [8];
  long local_138;
  long local_130;
  undefined1 auStack_128 [8];
  long local_120;
  long local_118;
  undefined1 auStack_110 [8];
  long local_108;
  long local_100;
  undefined1 auStack_f8 [8];
  long local_f0;
  long local_e8;
  undefined1 auStack_e0 [8];
  long local_d8;
  long local_d0;
  undefined1 auStack_c8 [8];
  long local_c0;
  long local_b8;
  undefined1 auStack_b0 [8];
  long local_a8;
  long local_a0;
  undefined1 auStack_98 [8];
  long local_90;
  long local_88 [2];
  long local_78;

                    /* catch() { ... } // from try @ 00b0094c with catch @ 00b02abc */
  local_78 = ___stack_chk_guard;
  Background::Background((Background *)this);
  *(undefined ***)this = &PTR__Background_Spooky_0147ebe0;
                    /* catch() { ... } // from try @ 00b00e98 with catch @ 00b02af4 */
  Surface::Surface((Surface *)(this + 0xb8));
  Surface::Surface((Surface *)(this + 0x118));
  Surface::Surface((Surface *)(this + 0x178));
  Surface::Surface((Surface *)(this + 0x1d8));
  Surface::Surface((Surface *)(this + 0x238));
                    /* catch() { ... } // from try @ 00b01458 with catch @ 00b02b2c */
  *(undefined8 *)(this + 0x2a8) = 0;
  *(undefined8 *)(this + 0x2a0) = 0;
  *(undefined8 *)(this + 0x298) = 0;
  this[0x19] = (Background_Spooky)0x0;
  *(undefined4 *)(this + 0x150) = 0;
  uVar4 = GetApp();
  FUN_010edbf8(&local_90,"game/evil_sky.rttex",auStack_98);
                    /* catch() { ... } // from try @ 00b01540 with catch @ 00b02b64 */
  App::GetSmartFileName(local_88,uVar4,&local_90);
  Surface::LoadFile((Surface *)(this + 0x118),local_88,0);
  if ((undefined8 *)(local_88[0] + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_88[0] + -8);
    do {
      iVar1 = *piVar6;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar6,0x10);
      if (bVar3) {
        *piVar6 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
                    /* catch() { ... } // from try @ 00b012f0 with catch @ 00b0316c
                       catch() { ... } // from try @ 00b013a4 with catch @ 00b0316c */
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_88[0] + -0x18));
    }
  }
                    /* catch() { ... } // from try @ 00b00b08 with catch @ 00b02b9c */
  if ((undefined8 *)(local_90 + -0x18) != &DAT_016128d0) {
                    /* catch() { ... } // from try @ 00b00dbc with catch @ 00b02f4c */
    piVar6 = (int *)(local_90 + -8);
                    /* catch() { ... } // from try @ 00b00dd0 with catch @ 00b02f50 */
    do {
      iVar1 = *piVar6;
                    /* catch() { ... } // from try @ 00b00de4 with catch @ 00b02f58 */
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar6,0x10);
      if (bVar3) {
        *piVar6 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
                    /* catch() { ... } // from try @ 00b00dfc with catch @ 00b02f60 */
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_90 + -0x18));
    }
  }
  *(undefined4 *)(this + 0x1b0) = 2;
  uVar4 = GetApp();
  FUN_010edbf8(&local_a8,"game/moon3.rttex",auStack_b0);
                    /* catch() { ... } // from try @ 00b00cc8 with catch @ 00b02bd4 */
  App::GetSmartFileName(&local_a0,uVar4,&local_a8);
  Surface::LoadFile((Surface *)(this + 0x178),&local_a0,0);
  if ((undefined8 *)(local_a0 + -0x18) != &DAT_016128d0) {
                    /* catch() { ... } // from try @ 00b00e08 with catch @ 00b02f68 */
                    /* catch() { ... } // from try @ 00b00e1c with catch @ 00b02f70 */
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
    }
  }
  if ((undefined8 *)(local_a8 + -0x18) != &DAT_016128d0) {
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
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_a8 + -0x18));
                    /* catch() { ... } // from try @ 00b0117c with catch @ 00b031dc */
    }
  }
                    /* catch() { ... } // from try @ 00b00f00 with catch @ 00b02c0c */
  *(undefined4 *)(this + 0xf0) = 2;
  uVar4 = GetApp();
  FUN_010edbf8(&local_c0,"game/spook_house.rttex",auStack_c8);
  App::GetSmartFileName(&local_b8,uVar4,&local_c0);
                    /* catch() { ... } // from try @ 00b015b4 with catch @ 00b02c44 */
  Surface::LoadFile((Surface *)(this + 0xb8),&local_b8,0);
  if ((undefined8 *)(local_b8 + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_b8 + -8);
    do {
      iVar1 = *piVar6;
                    /* catch() { ... } // from try @ 00b00e58 with catch @ 00b02fc8 */
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar6,0x10);
      if (bVar3) {
        *piVar6 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
                    /* catch() { ... } // from try @ 00b00e6c with catch @ 00b02fcc */
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_b8 + -0x18));
    }
  }
  if ((undefined8 *)(local_c0 + -0x18) != &DAT_016128d0) {
                    /* catch() { ... } // from try @ 00b00e80 with catch @ 00b02fd4 */
    piVar6 = (int *)(local_c0 + -8);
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
                    /* catch() { ... } // from try @ 00b011ac with catch @ 00b03218 */
      operator_delete((undefined8 *)(local_c0 + -0x18));
                    /* catch() { ... } // from try @ 00b011c0 with catch @ 00b0321c */
    }
  }
  *(undefined4 *)(this + 0x210) = 2;
  uVar4 = GetApp();
                    /* catch() { ... } // from try @ 00b01610 with catch @ 00b02c7c */
  FUN_010edbf8(&local_d8,"game/field2_back.rttex",auStack_e0);
  App::GetSmartFileName(&local_d0,uVar4,&local_d8);
  Surface::LoadFile((Surface *)(this + 0x1d8),&local_d0,0);
                    /* catch() { ... } // from try @ 00b01288 with catch @ 00b02cb4 */
  if ((undefined8 *)(local_d0 + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_d0 + -8);
    do {
      iVar1 = *piVar6;
                    /* catch() { ... } // from try @ 00b00ee8 with catch @ 00b0300c */
                    /* catch() { ... } // from try @ 00b00f68 with catch @ 00b03010 */
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar6,0x10);
      if (bVar3) {
        *piVar6 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
                    /* catch() { ... } // from try @ 00b011ec with catch @ 00b0322c */
    if (iVar1 < 1) {
                    /* catch() { ... } // from try @ 00b011f8 with catch @ 00b03234 */
      operator_delete((undefined8 *)(local_d0 + -0x18));
                    /* catch() { ... } // from try @ 00b0120c with catch @ 00b0323c */
    }
  }
  if ((undefined8 *)(local_d8 + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_d8 + -8);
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
      operator_delete((undefined8 *)(local_d8 + -0x18));
    }
  }
  *(undefined4 *)(this + 0x270) = 2;
  uVar4 = GetApp();
                    /* catch() { ... } // from try @ 00b00678 with catch @ 00b02cec */
  FUN_010edbf8(&local_f0,"game/field2_front.rttex",auStack_f8);
                    /* catch() { ... } // from try @ 00b0068c with catch @ 00b02cf8 */
                    /* catch() { ... } // from try @ 00b006a0 with catch @ 00b02d00 */
  App::GetSmartFileName(&local_e8,uVar4,&local_f0);
  Surface::LoadFile((Surface *)(this + 0x238),&local_e8,0);
  if ((undefined8 *)(local_e8 + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_e8 + -8);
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
      operator_delete((undefined8 *)(local_e8 + -0x18));
    }
  }
  if ((undefined8 *)(local_f0 + -0x18) != &DAT_016128d0) {
                    /* catch() { ... } // from try @ 00b01020 with catch @ 00b03064 */
    piVar6 = (int *)(local_f0 + -8);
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
                    /* catch() { ... } // from try @ 00b01248 with catch @ 00b03294 */
                    /* catch() { ... } // from try @ 00b0125c with catch @ 00b03298 */
      operator_delete((undefined8 *)(local_f0 + -0x18));
    }
  }
  puVar5 = operator_new__(0x128);
  this_00 = (Surface *)(puVar5 + 1);
                    /* catch() { ... } // from try @ 00b006f0 with catch @ 00b02d48 */
  *puVar5 = 3;
  Surface::Surface(this_00);
                    /* catch() { ... } // from try @ 00b00768 with catch @ 00b02d58 */
  Surface::Surface((Surface *)(puVar5 + 0xd));
                    /* catch() { ... } // from try @ 00b00870 with catch @ 00b02d68 */
                    /* catch() { ... } // from try @ 00b00884 with catch @ 00b02d6c */
  Surface::Surface((Surface *)(puVar5 + 0x19));
                    /* catch() { ... } // from try @ 00b00898 with catch @ 00b02d74 */
  *(Surface **)(this + 0xa0) = this_00;
  *(undefined4 *)(puVar5 + 8) = 2;
                    /* catch() { ... } // from try @ 00b008b0 with catch @ 00b02d7c */
  *(undefined4 *)(puVar5 + 0x14) = 2;
  *(undefined4 *)(puVar5 + 0x20) = 2;
                    /* catch() { ... } // from try @ 00b008bc with catch @ 00b02d84 */
  uVar4 = GetApp();
                    /* catch() { ... } // from try @ 00b008d0 with catch @ 00b02d8c */
  FUN_010edbf8(&local_108,"game/city_clouds3.rttex",auStack_110);
  App::GetSmartFileName(&local_100,uVar4,&local_108);
  Surface::LoadFile(this_00,&local_100,0);
  if ((undefined8 *)(local_100 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 00b03088 to 00c03093 has its CatchHandler @ 00b03b14 */
    piVar6 = (int *)(local_100 + -8);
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
      operator_delete((undefined8 *)(local_100 + -0x18));
    }
  }
  if ((undefined8 *)(local_108 + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_108 + -8);
    do {
      iVar1 = *piVar6;
                    /* try { // try from 00b030c0 to 00c030ef has its CatchHandler @ 00b030f4 */
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar6,0x10);
      if (bVar3) {
        *piVar6 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
                    /* catch() { ... } // from try @ 00b012d8 with catch @ 00b032d8 */
      operator_delete((undefined8 *)(local_108 + -0x18));
                    /* catch() { ... } // from try @ 00b013d0 with catch @ 00b032dc */
    }
  }
  lVar7 = *(long *)(this + 0xa0);
                    /* catch() { ... } // from try @ 00b0090c with catch @ 00b02de4 */
  uVar4 = GetApp();
                    /* catch() { ... } // from try @ 00b00920 with catch @ 00b02de8 */
                    /* catch() { ... } // from try @ 00b00934 with catch @ 00b02df0 */
  FUN_010edbf8(&local_120,"game/city_clouds2.rttex",auStack_128);
  App::GetSmartFileName(&local_118,uVar4,&local_120);
  Surface::LoadFile((Surface *)(lVar7 + 0x60),&local_118,0);
                    /* catch() { ... } // from try @ 00b0099c with catch @ 00b02e28 */
                    /* catch() { ... } // from try @ 00b009d4 with catch @ 00b02e2c */
  if ((undefined8 *)(local_118 + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_118 + -8);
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
      operator_delete((undefined8 *)(local_118 + -0x18));
    }
  }
  if ((undefined8 *)(local_120 + -0x18) != &DAT_016128d0) {
                    /* catch() { ... } // from try @ 00b030c0 with catch @ 00b030f4 */
                    /* catch() { ... } // from try @ 00b010e0 with catch @ 00b030f8 */
                    /* catch() { ... } // from try @ 00b01924 with catch @ 00b030fc */
    piVar6 = (int *)(local_120 + -8);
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
      operator_delete((undefined8 *)(local_120 + -0x18));
    }
  }
  lVar7 = *(long *)(this + 0xa0);
  uVar4 = GetApp();
  FUN_010edbf8(&local_138,"game/city_clouds1.rttex",auStack_140);
                    /* catch() { ... } // from try @ 00b00a8c with catch @ 00b02e64 */
                    /* catch() { ... } // from try @ 00b00ac4 with catch @ 00b02e68 */
                    /* catch() { ... } // from try @ 00b00ad8 with catch @ 00b02e6c */
  App::GetSmartFileName(&local_130,uVar4,&local_138);
  Surface::LoadFile((Surface *)(lVar7 + 0xc0),&local_130,0);
  if ((undefined8 *)(local_130 + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_130 + -8);
    do {
      iVar1 = *piVar6;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar6,0x10);
      if (bVar3) {
        *piVar6 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
                    /* catch() { ... } // from try @ 00b01a10 with catch @ 00b03134 */
    } while (cVar2 != '\0');
                    /* catch() { ... } // from try @ 00b01440 with catch @ 00b0332c */
                    /* catch() { ... } // from try @ 00b01478 with catch @ 00b03330 */
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_130 + -0x18));
    }
  }
  if ((undefined8 *)(local_138 + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_138 + -8);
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
                    /* try { // try from 00b03354 to 00c0335f has its CatchHandler @ 00b03b18 */
      operator_delete((undefined8 *)(local_138 + -0x18));
    }
  }
                    /* catch() { ... } // from try @ 00b00af4 with catch @ 00b02ea4 */
  *(undefined4 *)(this + 0x28) = 0x3f800000;
  *(undefined4 *)(this + 0x2c) = 0x3f800000;
                    /* catch() { ... } // from try @ 00b00b60 with catch @ 00b02ea8 */
  *(undefined4 *)(this + 0x1c) = 0x3f800000;
                    /* catch() { ... } // from try @ 00b00b74 with catch @ 00b02eac */
                    /* catch() { ... } // from try @ 00b00c24 with catch @ 00b02eb4 */
  uVar8 = RandomRangeFloat(0.0,512.0);
  *(undefined4 *)(this + 0xa8) = uVar8;
  uVar8 = RandomRangeFloat(0.0,512.0);
  *(undefined4 *)(this + 0xac) = uVar8;
  uVar8 = RandomRangeFloat(0.0,512.0);
  *(undefined4 *)(this + 0xb0) = uVar8;
  if (___stack_chk_guard != local_78) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
                    /* catch() { ... } // from try @ 00b00cb0 with catch @ 00b02f0c */
                    /* catch() { ... } // from try @ 00b00d8c with catch @ 00b02f10 */
                    /* catch() { ... } // from try @ 00b00da0 with catch @ 00b02f14 */
  return;
}
