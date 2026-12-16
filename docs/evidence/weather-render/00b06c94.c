/* WARNING: Removing unreachable block (ram,0x00b07670) */
/* WARNING: Removing unreachable block (ram,0x00b07630) */
/* WARNING: Removing unreachable block (ram,0x00b075f0) */
/* WARNING: Removing unreachable block (ram,0x00b075b0) */
/* WARNING: Removing unreachable block (ram,0x00b07570) */
/* WARNING: Removing unreachable block (ram,0x00b07530) */
/* WARNING: Removing unreachable block (ram,0x00b074f0) */
/* WARNING: Removing unreachable block (ram,0x00b074b0) */
/* WARNING: Removing unreachable block (ram,0x00b07470) */
/* WARNING: Removing unreachable block (ram,0x00b07450) */
/* WARNING: Removing unreachable block (ram,0x00b07490) */
/* WARNING: Removing unreachable block (ram,0x00b074d0) */
/* WARNING: Removing unreachable block (ram,0x00b07510) */
/* WARNING: Removing unreachable block (ram,0x00b07550) */
/* WARNING: Removing unreachable block (ram,0x00b07590) */
/* WARNING: Removing unreachable block (ram,0x00b075d0) */
/* WARNING: Removing unreachable block (ram,0x00b07610) */
/* WARNING: Removing unreachable block (ram,0x00b07650) */
/* WARNING: Removing unreachable block (ram,0x00b07690) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Growch::Background_Growch() */

void __thiscall Background_Growch::Background_Growch(Background_Growch *this)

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
  undefined1 auStack_160 [8];
  long local_158;
  long local_150;
  undefined1 auStack_148 [8];
  long local_140;
  undefined1 auStack_138 [8];
  long local_130;
  undefined1 auStack_128 [8];
  long local_120;
  undefined1 auStack_118 [8];
  long local_110;
  long local_108;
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
  local_68 = ___stack_chk_guard;
  Background::Background((Background *)this);
  pSVar8 = (Surface *)(this + 0xb8);
  *(undefined8 *)(this + 0xa4) = 0;
  *(undefined ***)this = &PTR__Background_Growch_0147eda0;
  Surface::Surface(pSVar8);
  *(undefined8 *)(this + 0x140) = 0;
  *(undefined8 *)(this + 0x148) = 0;
  *(undefined8 *)(this + 0x138) = 0;
  this[0x19] = (Background_Growch)0x1;
  *(undefined4 *)(this + 0xf0) = 0;
  Surface::SetSmoothing(pSVar8,true);
  uVar5 = GetApp();
  FUN_010edbf8(&local_80,"game/city_sky.rttex",auStack_88);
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
  puVar6 = operator_new__(0x128);
  pSVar8 = (Surface *)(puVar6 + 1);
  *puVar6 = 3;
  Surface::Surface(pSVar8);
  Surface::Surface((Surface *)(puVar6 + 0xd));
  Surface::Surface((Surface *)(puVar6 + 0x19));
  *(Surface **)(this + 0x118) = pSVar8;
  *(undefined4 *)(puVar6 + 8) = 2;
                    /* catch() { ... } // from try @ 00b069c0 with catch @ 00b06db8 */
  *(undefined4 *)(puVar6 + 0x14) = 2;
                    /* try { // try from 00b06dbc to 00c06e23 has its CatchHandler @ 00b06dbc
                       catch() { ... } // from try @ 00b06dbc with catch @ 00b06dbc
                       catch() { ... } // from try @ 00b06e48 with catch @ 00b06dbc
                       catch() { ... } // from try @ 00b07424 with catch @ 00b06dbc */
  *(undefined4 *)(puVar6 + 0x20) = 2;
  uVar5 = GetApp();
  FUN_010edbf8(&local_98,"game/snowy_hill.rttex",auStack_a0);
  App::GetSmartFileName(&local_90,uVar5,&local_98);
  Surface::LoadFile(pSVar8,&local_90,0);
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
                    /* catch() { ... } // from try @ 00b07064 with catch @ 00b074c4
                       catch() { ... } // from try @ 00b070e0 with catch @ 00b074c4 */
      operator_delete((undefined8 *)(local_98 + -0x18));
                    /* catch() { ... } // from try @ 00b07024 with catch @ 00b074cc */
    }
  }
  lVar9 = *(long *)(this + 0x118);
  uVar5 = GetApp();
                    /* try { // try from 00b06e24 to 00c06e37 has its CatchHandler @ 00b07980 */
                    /* try { // try from 00b06e38 to 00c06e47 has its CatchHandler @ 00b07988 */
  FUN_010edbf8(&local_b0,"game/hills2.rttex",auStack_b8);
                    /* try { // try from 00b06e48 to 00c06e7b has its CatchHandler @ 00b06dbc */
  App::GetSmartFileName(&local_a8,uVar5,&local_b0);
  Surface::LoadFile((Surface *)(lVar9 + 0x60),&local_a8,0);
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
                    /* try { // try from 00b06e7c to 00c06e87 has its CatchHandler @ 00b079dc */
  lVar9 = *(long *)(this + 0x118);
  uVar5 = GetApp();
  FUN_010edbf8(&local_c8,"game/hills1.rttex",auStack_d0);
  App::GetSmartFileName(&local_c0,uVar5,&local_c8);
  Surface::LoadFile((Surface *)(lVar9 + 0xc0),&local_c0,0);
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
                    /* try { // try from 00b072b4 to 00c072c3 has its CatchHandler @ 00b079e4 */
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
  puVar6 = operator_new__(0x128);
  pSVar8 = (Surface *)(puVar6 + 1);
  *puVar6 = 3;
  Surface::Surface(pSVar8);
  Surface::Surface((Surface *)(puVar6 + 0xd));
  Surface::Surface((Surface *)(puVar6 + 0x19));
  *(Surface **)(this + 0xb0) = pSVar8;
  *(undefined4 *)(puVar6 + 8) = 2;
  *(undefined4 *)(puVar6 + 0x14) = 2;
  *(undefined4 *)(puVar6 + 0x20) = 2;
  uVar5 = GetApp();
  FUN_010edbf8(&local_e0,"game/city_clouds3.rttex",auStack_e8);
  App::GetSmartFileName(&local_d8,uVar5,&local_e0);
  Surface::LoadFile(pSVar8,&local_d8,0);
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
  if ((undefined8 *)(local_e0 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 00b072ec to 00c072f7 has its CatchHandler @ 00b07ac4 */
    piVar7 = (int *)(local_e0 + -8);
    do {
      iVar1 = *piVar7;
                    /* try { // try from 00b07300 to 00c07307 has its CatchHandler @ 00b07ad0 */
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
  lVar9 = *(long *)(this + 0xb0);
  uVar5 = GetApp();
  FUN_010edbf8(&local_f8,"game/city_clouds2.rttex",auStack_100);
  App::GetSmartFileName(&local_f0,uVar5,&local_f8);
  Surface::LoadFile((Surface *)(lVar9 + 0x60),&local_f0,0);
  if ((undefined8 *)(local_f0 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 00b0730c to 00c0731f has its CatchHandler @ 00b07ad8 */
    piVar7 = (int *)(local_f0 + -8);
    do {
      iVar1 = *piVar7;
                    /* try { // try from 00b07320 to 00c07333 has its CatchHandler @ 00b07ae0 */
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
                    /* try { // try from 00b07334 to 00c07347 has its CatchHandler @ 00b07ae8 */
    piVar7 = (int *)(local_f8 + -8);
    do {
      iVar1 = *piVar7;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar3) {
        *piVar7 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
                    /* try { // try from 00b0734c to 00c0737b has its CatchHandler @ 00b07a74 */
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_f8 + -0x18));
    }
  }
  lVar9 = *(long *)(this + 0xb0);
  uVar5 = GetApp();
  FUN_010edbf8(&local_110,"game/city_clouds1.rttex",auStack_118);
  App::GetSmartFileName(&local_108,uVar5,&local_110);
                    /* try { // try from 00b07024 to 00c07033 has its CatchHandler @ 00b074cc */
  Surface::LoadFile((Surface *)(lVar9 + 0xc0),&local_108,0);
                    /* try { // try from 00b07034 to 00c07047 has its CatchHandler @ 00b074d4 */
  if ((undefined8 *)(local_108 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_108 + -8);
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
      operator_delete((undefined8 *)(local_108 + -0x18));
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
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_110 + -0x18));
    }
  }
  *(undefined8 *)(this + 0x120) = 0;
  *(undefined4 *)(this + 0x28) = 0x3f800000;
  *(undefined4 *)(this + 0x2c) = 0x3f800000;
  *(undefined4 *)(this + 0x1c) = 0x3f800000;
                    /* try { // try from 00b07064 to 00c07093 has its CatchHandler @ 00b074c4 */
  uVar10 = RandomRangeFloat(0.0,512.0);
  *(undefined4 *)(this + 0x128) = uVar10;
  uVar10 = RandomRangeFloat(0.0,512.0);
  *(undefined4 *)(this + 300) = uVar10;
  uVar10 = RandomRangeFloat(0.0,512.0);
  *(undefined4 *)(this + 0x130) = uVar10;
                    /* try { // try from 00b07094 to 00c0709f has its CatchHandler @ 00b07620 */
  FUN_010edbf8(&local_120,"",auStack_128);
  FUN_010edbf8(&local_130,"",auStack_138);
  FUN_010edbf8(&local_140,"",auStack_148);
  uVar5 = GetApp();
                    /* try { // try from 00b070e0 to 00c07103 has its CatchHandler @ 00b074c4 */
  FUN_010edbf8(&local_158,"audio/wind_loop.wav",auStack_160);
  App::GetSmartFileName(&local_150,uVar5,&local_158);
                    /* try { // try from 00b0710c to 00c07113 has its CatchHandler @ 00b07710 */
  LoopingSound::Init((LoopingSound *)(this + 0x40),&local_120,&local_130,&local_140,&local_150,0);
                    /* try { // try from 00b0711c to 00c07123 has its CatchHandler @ 00b07718 */
  if ((undefined8 *)(local_150 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_150 + -8);
    do {
                    /* try { // try from 00b073ac to 00c073bf has its CatchHandler @ 00b07b20 */
      iVar1 = *piVar7;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar3) {
        *piVar7 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
                    /* catch() { ... } // from try @ 00b07094 with catch @ 00b07620 */
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_150 + -0x18));
    }
  }
                    /* try { // try from 00b0712c to 00c07133 has its CatchHandler @ 00b07720 */
  if ((undefined8 *)(local_158 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 00b073c0 to 00c073d3 has its CatchHandler @ 00b07b28 */
    piVar7 = (int *)(local_158 + -8);
    do {
      iVar1 = *piVar7;
                    /* try { // try from 00b073d4 to 00c073e7 has its CatchHandler @ 00b07b30 */
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar3) {
        *piVar7 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_158 + -0x18));
    }
  }
  if ((undefined8 *)(local_140 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 00b073ec to 00c07423 has its CatchHandler @ 00b07a3c */
    piVar7 = (int *)(local_140 + -8);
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
      operator_delete((undefined8 *)(local_140 + -0x18));
    }
  }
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
                    /* try { // try from 00b07424 to 00c07c13 has its CatchHandler @ 00b06dbc */
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_130 + -0x18));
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
                    /* try { // try from 00b07170 to 00c07177 has its CatchHandler @ 00b07728 */
  (**(code **)(*(long *)this + 0x38))(0x3f800000,this);
                    /* try { // try from 00b07178 to 00c0719f has its CatchHandler @ 00b07734 */
  if (lVar4 != local_68) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
  return;
}
