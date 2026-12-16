/* WARNING: Removing unreachable block (ram,0x00affa18) */
/* WARNING: Removing unreachable block (ram,0x00aff9d8) */
/* WARNING: Removing unreachable block (ram,0x00aff998) */
/* WARNING: Removing unreachable block (ram,0x00aff958) */
/* WARNING: Removing unreachable block (ram,0x00aff918) */
/* WARNING: Removing unreachable block (ram,0x00aff8d8) */
/* WARNING: Removing unreachable block (ram,0x00aff898) */
/* WARNING: Removing unreachable block (ram,0x00aff878) */
/* WARNING: Removing unreachable block (ram,0x00aff8b8) */
/* WARNING: Removing unreachable block (ram,0x00aff8f8) */
/* WARNING: Removing unreachable block (ram,0x00aff938) */
/* WARNING: Removing unreachable block (ram,0x00aff978) */
/* WARNING: Removing unreachable block (ram,0x00aff9b8) */
/* WARNING: Removing unreachable block (ram,0x00aff9f8) */
/* WARNING: Removing unreachable block (ram,0x00affa38) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_City::Background_City() */

void __thiscall Background_City::Background_City(Background_City *this)

{
  int iVar1;
  char cVar2;
  bool bVar3;
  long lVar4;
  undefined8 uVar5;
  undefined8 *puVar6;
  int *piVar7;
  Surface *pSVar8;
  long lVar9;
  undefined4 uVar10;
  undefined1 auStack_140 [8];
  long local_138;
  long local_130;
  undefined1 auStack_128 [8];
  long local_120;
  undefined1 auStack_118 [8];
  long local_110;
  undefined1 auStack_108 [8];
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

  lVar4 = ___stack_chk_guard;
                    /* catch() { ... } // from try @ 00afdc8c with catch @ 00aff250 */
                    /* catch() { ... } // from try @ 00afddf0 with catch @ 00aff254 */
                    /* catch() { ... } // from try @ 00afdf54 with catch @ 00aff258 */
                    /* catch() { ... } // from try @ 00afe0b8 with catch @ 00aff25c */
                    /* catch() { ... } // from try @ 00afe25c with catch @ 00aff260 */
                    /* catch() { ... } // from try @ 00afe358 with catch @ 00aff264 */
                    /* catch() { ... } // from try @ 00afe45c with catch @ 00aff268 */
                    /* catch() { ... } // from try @ 00afe560 with catch @ 00aff26c */
                    /* catch() { ... } // from try @ 00afe664 with catch @ 00aff270 */
                    /* catch() { ... } // from try @ 00afe7e8 with catch @ 00aff274 */
                    /* catch() { ... } // from try @ 00afe94c with catch @ 00aff278 */
                    /* catch() { ... } // from try @ 00afe9e0 with catch @ 00aff27c */
  local_78 = ___stack_chk_guard;
                    /* catch() { ... } // from try @ 00afeb18 with catch @ 00aff280 */
                    /* catch() { ... } // from try @ 00aff428 with catch @ 00aff284 */
  Background::Background((Background *)this);
  *(undefined ***)this = &PTR__Background_City_0147ea90;
  Surface::Surface((Surface *)(this + 0xa8));
  pSVar8 = (Surface *)(this + 0x108);
  Surface::Surface(pSVar8);
  *(undefined8 *)(this + 0x180) = 0;
  *(undefined8 *)(this + 0x188) = 0;
  *(undefined8 *)(this + 0x178) = 0;
  this[0x19] = (Background_City)0x0;
  *(undefined4 *)(this + 0x140) = 0;
  Surface::SetSmoothing(pSVar8,true);
  uVar5 = GetApp();
                    /* try { // try from 00aff2dc to 00bff303 has its CatchHandler @ 00aff3a0 */
  FUN_010edbf8(&local_90,"game/city_sky.rttex",auStack_98);
  App::GetSmartFileName(local_88,uVar5,&local_90);
  Surface::LoadFile(pSVar8,local_88,0);
  if ((undefined8 *)(local_88[0] + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_88[0] + -8);
                    /* catch() { ... } // from try @ 00aff560 with catch @ 00aff668 */
    do {
      iVar1 = *piVar7;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar3) {
        *piVar7 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
                    /* try { // try from 00aff884 to 00bff897 has its CatchHandler @ 00aff988 */
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_88[0] + -0x18));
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
                    /* try { // try from 00aff8b4 to 00bff9a3 has its CatchHandler @ 00aff84c */
    }
  }
  *(undefined4 *)(this + 0xe0) = 2;
  uVar5 = GetApp();
                    /* try { // try from 00aff348 to 00bff377 has its CatchHandler @ 00aff434 */
  FUN_010edbf8(&local_a8,"game/city_skyline.rttex",auStack_b0);
  App::GetSmartFileName(&local_a0,uVar5,&local_a8);
  Surface::LoadFile((Surface *)(this + 0xa8),&local_a0,0);
                    /* try { // try from 00aff378 to 00bff37f has its CatchHandler @ 00aff3a0 */
  if ((undefined8 *)(local_a0 + -0x18) != &DAT_016128d0) {
                    /* catch() { ... } // from try @ 00aff470 with catch @ 00aff6a8 */
                    /* catch() { ... } // from try @ 00aff484 with catch @ 00aff6ac */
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
  puVar6 = operator_new__(0x128);
  pSVar8 = (Surface *)(puVar6 + 1);
                    /* catch() { ... } // from try @ 00aff2dc with catch @ 00aff3a0
                       catch() { ... } // from try @ 00aff378 with catch @ 00aff3a0 */
  *puVar6 = 3;
  Surface::Surface(pSVar8);
                    /* try { // try from 00aff3c0 to 00bff3cb has its CatchHandler @ 00aff43c */
  Surface::Surface((Surface *)(puVar6 + 0xd));
  Surface::Surface((Surface *)(puVar6 + 0x19));
  *(Surface **)(this + 0xa0) = pSVar8;
  *(undefined4 *)(puVar6 + 8) = 2;
  *(undefined4 *)(puVar6 + 0x14) = 2;
  *(undefined4 *)(puVar6 + 0x20) = 2;
  uVar5 = GetApp();
                    /* try { // try from 00aff3f8 to 00bff427 has its CatchHandler @ 00aff438 */
  FUN_010edbf8(&local_c0,"game/city_clouds3.rttex",auStack_c8);
  App::GetSmartFileName(&local_b8,uVar5,&local_c0);
  Surface::LoadFile(pSVar8,&local_b8,0);
                    /* try { // try from 00aff428 to 00bff43f has its CatchHandler @ 00aff284 */
  if ((undefined8 *)(local_b8 + -0x18) != &DAT_016128d0) {
                    /* catch() { ... } // from try @ 00aff4b0 with catch @ 00aff6f0 */
    piVar7 = (int *)(local_b8 + -8);
                    /* catch() { ... } // from try @ 00aff4c8 with catch @ 00aff6f8 */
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
      operator_delete((undefined8 *)(local_b8 + -0x18));
    }
  }
                    /* catch() { ... } // from try @ 00aff348 with catch @ 00aff434 */
                    /* catch() { ... } // from try @ 00aff3f8 with catch @ 00aff438 */
                    /* catch() { ... } // from try @ 00aff3c0 with catch @ 00aff43c */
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
                    /* catch() { ... } // from try @ 00aff89c with catch @ 00aff934 */
    }
  }
                    /* try { // try from 00aff440 to 00bff46f has its CatchHandler @ 00aff440
                       catch() { ... } // from try @ 00aff440 with catch @ 00aff440
                       catch() { ... } // from try @ 00aff4d4 with catch @ 00aff440
                       catch() { ... } // from try @ 00aff58c with catch @ 00aff440 */
  lVar9 = *(long *)(this + 0xa0);
  uVar5 = GetApp();
  FUN_010edbf8(&local_d8,"game/city_clouds2.rttex",auStack_e0);
  App::GetSmartFileName(&local_d0,uVar5,&local_d8);
                    /* try { // try from 00aff470 to 00bff483 has its CatchHandler @ 00aff6a8 */
  Surface::LoadFile((Surface *)(lVar9 + 0x60),&local_d0,0);
                    /* try { // try from 00aff484 to 00bff493 has its CatchHandler @ 00aff6ac */
  if ((undefined8 *)(local_d0 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_d0 + -8);
    do {
      iVar1 = *piVar7;
                    /* catch() { ... } // from try @ 00aff540 with catch @ 00aff74c */
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar3) {
        *piVar7 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_d0 + -0x18));
    }
  }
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
  lVar9 = *(long *)(this + 0xa0);
  uVar5 = GetApp();
                    /* try { // try from 00aff4b0 to 00bff4c3 has its CatchHandler @ 00aff6f0 */
  FUN_010edbf8(&local_f0,"game/city_clouds1.rttex",auStack_f8);
                    /* try { // try from 00aff4c8 to 00bff4d3 has its CatchHandler @ 00aff6f8 */
  App::GetSmartFileName(&local_e8,uVar5,&local_f0);
                    /* try { // try from 00aff4d4 to 00bff53f has its CatchHandler @ 00aff440 */
  Surface::LoadFile((Surface *)(lVar9 + 0xc0),&local_e8,0);
  if ((undefined8 *)(local_e8 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_e8 + -8);
    do {
      iVar1 = *piVar7;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar3) {
        *piVar7 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
                    /* catch() { ... } // from try @ 00aff884 with catch @ 00aff988 */
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_e8 + -0x18));
    }
  }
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
                    /* try { // try from 00aff9a4 to 00bffa1b has its CatchHandler @ 00aff9a4
                       catch() { ... } // from try @ 00aff9a4 with catch @ 00aff9a4
                       catch() { ... } // from try @ 00affa3c with catch @ 00aff9a4
                       catch() { ... } // from try @ 00affacc with catch @ 00aff9a4
                       catch() { ... } // from try @ 00affb18 with catch @ 00aff9a4
                       catch() { ... } // from try @ 00affb74 with catch @ 00aff9a4
                       catch() { ... } // from try @ 00affba4 with catch @ 00aff9a4
                       catch() { ... } // from try @ 00affbd8 with catch @ 00aff9a4
                       catch() { ... } // from try @ 00affd3c with catch @ 00aff9a4
                       catch() { ... } // from try @ 00affd98 with catch @ 00aff9a4 */
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_f0 + -0x18));
    }
  }
  *(undefined4 *)(this + 0x28) = 0x3f800000;
  *(undefined4 *)(this + 0x2c) = 0x3f800000;
  *(undefined4 *)(this + 0x1c) = 0x3f800000;
  uVar10 = RandomRangeFloat(0.0,512.0);
  *(undefined4 *)(this + 0x168) = uVar10;
  uVar10 = RandomRangeFloat(0.0,512.0);
  *(undefined4 *)(this + 0x16c) = uVar10;
  uVar10 = RandomRangeFloat(0.0,512.0);
                    /* try { // try from 00aff540 to 00bff54f has its CatchHandler @ 00aff74c */
  *(undefined4 *)(this + 0x170) = uVar10;
  FUN_010edbf8(&local_100,"",auStack_108);
                    /* try { // try from 00aff560 to 00bff58b has its CatchHandler @ 00aff668 */
  FUN_010edbf8(&local_110,"",auStack_118);
  FUN_010edbf8(&local_120,"",auStack_128);
  uVar5 = GetApp();
                    /* try { // try from 00aff58c to 00bff777 has its CatchHandler @ 00aff440 */
  FUN_010edbf8(&local_138,"audio/rain_loop.wav",auStack_140);
  App::GetSmartFileName(&local_130,uVar5,&local_138);
  LoopingSound::Init((LoopingSound *)(this + 0x40),&local_100,&local_110,&local_120,&local_130,0);
  if ((undefined8 *)(local_130 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_130 + -8);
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
      operator_delete((undefined8 *)(local_130 + -0x18));
    }
  }
  if ((undefined8 *)(local_138 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_138 + -8);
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
      operator_delete((undefined8 *)(local_138 + -0x18));
    }
  }
  if ((undefined8 *)(local_120 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_120 + -8);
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
      operator_delete((undefined8 *)(local_120 + -0x18));
    }
  }
  if ((undefined8 *)(local_110 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_110 + -8);
    do {
      iVar1 = *piVar7;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar3) {
        *piVar7 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
                    /* try { // try from 00aff84c to 00bff883 has its CatchHandler @ 00aff84c
                       catch() { ... } // from try @ 00aff84c with catch @ 00aff84c
                       catch() { ... } // from try @ 00aff8b4 with catch @ 00aff84c */
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
                    /* try { // try from 00affa2c to 00bffa3b has its CatchHandler @ 00b001a0 */
      operator_delete((undefined8 *)(local_110 + -0x18));
    }
  }
  if ((undefined8 *)(local_100 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_100 + -8);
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
      operator_delete((undefined8 *)(local_100 + -0x18));
    }
  }
  (**(code **)(*(long *)this + 0x38))(0x3f800000,this);
  if (lVar4 != local_78) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
  return;
}
