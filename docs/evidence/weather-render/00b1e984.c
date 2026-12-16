/* WARNING: Removing unreachable block (ram,0x00b1fd08) */
/* WARNING: Removing unreachable block (ram,0x00b1fcc8) */
/* WARNING: Removing unreachable block (ram,0x00b1fc88) */
/* WARNING: Removing unreachable block (ram,0x00b1fc48) */
/* WARNING: Removing unreachable block (ram,0x00b1fc08) */
/* WARNING: Removing unreachable block (ram,0x00b1fbc8) */
/* WARNING: Removing unreachable block (ram,0x00b1fb88) */
/* WARNING: Removing unreachable block (ram,0x00b1fb48) */
/* WARNING: Removing unreachable block (ram,0x00b1fb08) */
/* WARNING: Removing unreachable block (ram,0x00b1fac8) */
/* WARNING: Removing unreachable block (ram,0x00b1fa88) */
/* WARNING: Removing unreachable block (ram,0x00b1fa48) */
/* WARNING: Removing unreachable block (ram,0x00b1fa08) */
/* WARNING: Removing unreachable block (ram,0x00b1f9e8) */
/* WARNING: Removing unreachable block (ram,0x00b1fa28) */
/* WARNING: Removing unreachable block (ram,0x00b1fa68) */
/* WARNING: Removing unreachable block (ram,0x00b1faa8) */
/* WARNING: Removing unreachable block (ram,0x00b1fae8) */
/* WARNING: Removing unreachable block (ram,0x00b1fb28) */
/* WARNING: Removing unreachable block (ram,0x00b1fb68) */
/* WARNING: Removing unreachable block (ram,0x00b1fba8) */
/* WARNING: Removing unreachable block (ram,0x00b1fbe8) */
/* WARNING: Removing unreachable block (ram,0x00b1fc28) */
/* WARNING: Removing unreachable block (ram,0x00b1fc68) */
/* WARNING: Removing unreachable block (ram,0x00b1fca8) */
/* WARNING: Removing unreachable block (ram,0x00b1fce8) */
/* WARNING: Removing unreachable block (ram,0x00b20264) */
/* Background_StPatricks::Init(bool) */

void Background_StPatricks::Init(bool param_1)

{
  char cVar1;
  bool bVar2;
  int iVar3;
  int iVar4;
  Background_Customizable *this;
  SurfaceAnim *pSVar5;
  undefined8 uVar6;
  int extraout_w1;
  int extraout_w1_00;
  int extraout_w1_01;
  int extraout_w1_02;
  int extraout_w1_03;
  int extraout_w1_04;
  int extraout_w1_05;
  int extraout_w1_06;
  int extraout_w1_07;
  int extraout_w1_08;
  int *piVar7;
  code *pcVar8;
  float fVar9;
  float fVar10;
  undefined1 auStack_1348 [8];
  long local_1340;
  long local_1338;
  undefined1 auStack_1330 [8];
  long local_1328;
  undefined1 auStack_1320 [8];
  long local_1318;
  undefined1 auStack_1310 [8];
  long local_1308;
  float local_12fc;
  float local_12f4;
  float local_12f0;
  float local_12e8;
  float local_12e0;
  float local_12d8;
  float local_12cc;
  float local_12c4;
  undefined1 auStack_12c0 [8];
  long local_12b8;
  long local_12b0;
  float local_12a8;
  float local_12a0;
  float local_1294;
  float local_128c;
  undefined1 auStack_1288 [8];
  long local_1280;
  long local_1278;
  undefined1 auStack_1270 [8];
  long local_1268;
  long local_1260;
  undefined1 auStack_1258 [8];
  long local_1250;
  long local_1248;
  undefined1 auStack_1240 [8];
  long local_1238;
  long local_1230;
  undefined1 auStack_1228 [8];
  long local_1220;
  long local_1218;
  undefined1 auStack_1210 [8];
  long local_1208;
  long local_1200;
  undefined1 auStack_11f8 [8];
  long local_11f0;
  long local_11e8;
  undefined1 auStack_11e0 [8];
  long local_11d8;
  long local_11d0;
  float local_11c4;
  float local_11bc;
  undefined4 local_11b8;
  float local_11b4;
  undefined1 auStack_11b0 [8];
  long local_11a8;
  float local_119c;
  float local_1194;
  undefined4 local_1190;
  float local_118c;
  undefined1 auStack_1188 [8];
  long local_1180;
  float local_1174;
  float local_116c;
  undefined4 local_1168;
  float local_1164;
  undefined1 auStack_1160 [8];
  long local_1158;
  float local_1150;
  float local_1148;
  RenderObject aRStack_1138 [1064];
  undefined8 local_d10;
  undefined4 local_d08;
  float local_d04;
  undefined4 local_d00;
  undefined1 local_cfc;
  undefined1 local_cfb;
  undefined4 local_cf8;
  undefined4 local_cf4;
  undefined4 local_cf0;
  undefined1 local_ce4;
  undefined1 local_ce3;
  undefined1 local_ce2;
  float local_be0;
  float local_bdc;
  undefined4 local_b60;
  undefined4 local_b5c;
  undefined4 local_ae0;
  float local_adc;
  undefined4 local_ad8;
  float local_ad4;
  undefined8 local_ac8;
  undefined4 local_a48;
  undefined4 local_a44;
  undefined4 local_a40;
  undefined4 local_a00;
  undefined4 local_9fc;
  undefined4 local_9f8;
  undefined4 local_9f4;
  float local_9f0;
  undefined1 local_9eb;
  undefined4 local_988;
  undefined1 local_984;
  undefined1 local_974;
  undefined4 local_920;
  RenderObject aRStack_8e8 [1064];
  undefined8 local_4c0;
  float local_4b8;
  float local_4b4;
  undefined4 local_4b0;
  undefined1 local_4ac;
  undefined1 local_4ab;
  undefined4 local_4a8;
  undefined4 local_4a4;
  undefined4 local_4a0;
  undefined1 local_494;
  undefined1 local_493;
  undefined1 local_492;
  float local_390;
  float local_38c;
  undefined4 local_310;
  undefined4 local_30c;
  undefined4 local_290;
  float local_28c;
  undefined4 local_288;
  float local_284;
  undefined8 local_278;
  undefined4 local_1f8;
  undefined4 local_1f4;
  undefined4 local_1f0;
  undefined4 local_1b0;
  undefined4 local_1ac;
  undefined4 local_1a8;
  float local_1a4;
  float local_1a0;
  undefined1 local_19b;
  undefined4 local_138;
  undefined1 local_134;
  undefined1 local_124;

  this = (Background_Customizable *)(ulong)param_1;
  Background_Customizable::SetBackColor(this,0xf28224ff);
  GetScreenRect();
  pcVar8 = *(code **)(*(long *)this + 0x40);
  FUN_010edbf8(&local_1158,"game/green_hills3.rttex",auStack_1160);
  GetScreenRect();
  fVar10 = (local_1148 - local_1150) * 0.0009765625;
  local_1164 = (local_116c - local_1174) * 0.75;
  local_1168 = 0;
  (*pcVar8)(fVar10,0x41200000,this,1000,0,&local_1158,0xffffffff,&local_1168,0);
  if ((undefined8 *)(local_1158 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_1158 + -8);
    do {
      iVar4 = *piVar7;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar2) {
        *piVar7 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
                    /* try { // try from 00b1f9fc to 00c1fa2b has its CatchHandler @ 00b1f9fc
                       catch() { ... } // from try @ 00b1f9fc with catch @ 00b1f9fc
                       catch() { ... } // from try @ 00b1fa50 with catch @ 00b1f9fc
                       catch() { ... } // from try @ 00b1fa98 with catch @ 00b1f9fc
                       catch() { ... } // from try @ 00b1fb1c with catch @ 00b1f9fc */
      operator_delete((undefined8 *)(local_1158 + -0x18));
    }
  }
  pcVar8 = *(code **)(*(long *)this + 0x40);
  FUN_010edbf8(&local_1180,"game/green_hills2.rttex",auStack_1188);
  GetScreenRect();
  local_1190 = 0;
  local_118c = local_1194 - local_119c;
  (*pcVar8)(fVar10,0x41f00000,this,900,1,&local_1180,0xffffffff,&local_1190,0);
  if ((undefined8 *)(local_1180 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_1180 + -8);
    do {
      iVar4 = *piVar7;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar2) {
        *piVar7 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_1180 + -0x18));
    }
  }
  pcVar8 = *(code **)(*(long *)this + 0x40);
  FUN_010edbf8(&local_11a8,"game/green_hills1.rttex",auStack_11b0);
  GetScreenRect();
  local_11b8 = 0;
  local_11b4 = (local_11bc - local_11c4) * 1.01;
  (*pcVar8)(fVar10,0x42480000,this,800,2,&local_11a8,0xffffffff,&local_11b8,0);
  if ((undefined8 *)(local_11a8 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_11a8 + -8);
    do {
      iVar4 = *piVar7;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar2) {
        *piVar7 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
                    /* try { // try from 00b1fa40 to 00c1fa4f has its CatchHandler @ 00b1fc04 */
      operator_delete((undefined8 *)(local_11a8 + -0x18));
    }
  }
  pSVar5 = operator_new(0x70);
  SurfaceAnim::SurfaceAnim(pSVar5);
  *(SurfaceAnim **)(this + 0xb8) = pSVar5;
  *(undefined4 *)(pSVar5 + 0x38) = 2;
  uVar6 = GetApp();
  FUN_010edbf8(&local_11d8,"game/shamrock_1.rttex",auStack_11e0);
  App::GetSmartFileName(&local_11d0,uVar6,&local_11d8);
  Surface::LoadFile((Surface *)pSVar5,&local_11d0,0);
  if ((undefined8 *)(local_11d0 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_11d0 + -8);
    do {
      iVar4 = *piVar7;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar2) {
        *piVar7 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_11d0 + -0x18));
    }
  }
  if ((undefined8 *)(local_11d8 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_11d8 + -8);
    do {
      iVar4 = *piVar7;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar2) {
        *piVar7 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
                    /* try { // try from 00b1fa74 to 00c1fa87 has its CatchHandler @ 00b1fc48 */
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_11d8 + -0x18));
    }
  }
  pSVar5 = operator_new(0x70);
  SurfaceAnim::SurfaceAnim(pSVar5);
  *(SurfaceAnim **)(this + 0xc0) = pSVar5;
  *(undefined4 *)(pSVar5 + 0x38) = 2;
  uVar6 = GetApp();
  FUN_010edbf8(&local_11f0,"game/shamrock_2.rttex",auStack_11f8);
  App::GetSmartFileName(&local_11e8,uVar6,&local_11f0);
  Surface::LoadFile((Surface *)pSVar5,&local_11e8,0);
  if ((undefined8 *)(local_11e8 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_11e8 + -8);
    do {
      iVar4 = *piVar7;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar2) {
        *piVar7 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
                    /* try { // try from 00b1fa98 to 00c1fb0b has its CatchHandler @ 00b1f9fc */
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_11e8 + -0x18));
    }
  }
  if ((undefined8 *)(local_11f0 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_11f0 + -8);
    do {
      iVar4 = *piVar7;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar2) {
        *piVar7 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_11f0 + -0x18));
    }
  }
  pSVar5 = operator_new(0x70);
  SurfaceAnim::SurfaceAnim(pSVar5);
  *(SurfaceAnim **)(this + 200) = pSVar5;
  *(undefined4 *)(pSVar5 + 0x38) = 2;
  uVar6 = GetApp();
  FUN_010edbf8(&local_1208,"game/shamrock_3.rttex",auStack_1210);
  App::GetSmartFileName(&local_1200,uVar6,&local_1208);
  Surface::LoadFile((Surface *)pSVar5,&local_1200,0);
  if ((undefined8 *)(local_1200 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_1200 + -8);
    do {
      iVar4 = *piVar7;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar2) {
        *piVar7 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_1200 + -0x18));
    }
  }
  if ((undefined8 *)(local_1208 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_1208 + -8);
    do {
      iVar4 = *piVar7;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar2) {
        *piVar7 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_1208 + -0x18));
    }
  }
  pSVar5 = operator_new(0x70);
  SurfaceAnim::SurfaceAnim(pSVar5);
  *(SurfaceAnim **)(this + 0xd0) = pSVar5;
  *(undefined4 *)(pSVar5 + 0x38) = 2;
  uVar6 = GetApp();
  FUN_010edbf8(&local_1220,"game/shamrock_4.rttex",auStack_1228);
  App::GetSmartFileName(&local_1218,uVar6,&local_1220);
  Surface::LoadFile((Surface *)pSVar5,&local_1218,0);
  if ((undefined8 *)(local_1218 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_1218 + -8);
    do {
      iVar4 = *piVar7;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar2) {
        *piVar7 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
                    /* try { // try from 00b1fb1c to 00c1fce3 has its CatchHandler @ 00b1f9fc */
      operator_delete((undefined8 *)(local_1218 + -0x18));
    }
  }
  if ((undefined8 *)(local_1220 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_1220 + -8);
    do {
      iVar4 = *piVar7;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar2) {
        *piVar7 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_1220 + -0x18));
    }
  }
  pSVar5 = operator_new(0x70);
  SurfaceAnim::SurfaceAnim(pSVar5);
  *(SurfaceAnim **)(this + 0xd8) = pSVar5;
  *(undefined4 *)(pSVar5 + 0x38) = 2;
  uVar6 = GetApp();
  FUN_010edbf8(&local_1238,"game/shamrock_5.rttex",auStack_1240);
  App::GetSmartFileName(&local_1230,uVar6,&local_1238);
  Surface::LoadFile((Surface *)pSVar5,&local_1230,0);
  if ((undefined8 *)(local_1230 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_1230 + -8);
    do {
      iVar4 = *piVar7;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar2) {
        *piVar7 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_1230 + -0x18));
    }
  }
  if ((undefined8 *)(local_1238 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_1238 + -8);
    do {
      iVar4 = *piVar7;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar2) {
        *piVar7 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_1238 + -0x18));
    }
  }
  pSVar5 = operator_new(0x70);
  SurfaceAnim::SurfaceAnim(pSVar5);
  *(SurfaceAnim **)(this + 0xe0) = pSVar5;
  *(undefined4 *)(pSVar5 + 0x38) = 2;
  uVar6 = GetApp();
  FUN_010edbf8(&local_1250,"game/shamrock_6.rttex",auStack_1258);
  App::GetSmartFileName(&local_1248,uVar6,&local_1250);
  Surface::LoadFile((Surface *)pSVar5,&local_1248,0);
  if ((undefined8 *)(local_1248 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_1248 + -8);
    do {
      iVar4 = *piVar7;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar2) {
        *piVar7 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_1248 + -0x18));
    }
  }
  if ((undefined8 *)(local_1250 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_1250 + -8);
    do {
      iVar4 = *piVar7;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar2) {
        *piVar7 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_1250 + -0x18));
    }
  }
  iVar4 = 0;
  do {
    iVar3 = Random(0x44c);
    fVar9 = (float)iVar3;
    AddShamrock((Background_StPatricks *)this,fVar10,iVar4,fVar9,
                ((fVar9 / 1100.0) * (1100.0 - fVar9) * 0.25 + 1.0) * 0.5 + 32.0,true,0x20);
    iVar4 = iVar4 + 1;
  } while (iVar4 != 0x20);
  iVar4 = Random(0x10);
  AddShamrock((Background_StPatricks *)this,fVar10,0,(float)iVar4,
              (16.0 - (float)iVar4) * 0.25 * 1.1 + 1.0 + 32.0,false,8);
  iVar4 = Random(0x10);
  AddShamrock((Background_StPatricks *)this,fVar10,1,(float)iVar4,
              (16.0 - (float)iVar4) * 0.25 * 1.1 + 1.0 + 32.0,false,8);
  iVar4 = Random(0x10);
  AddShamrock((Background_StPatricks *)this,fVar10,2,(float)iVar4,
              (16.0 - (float)iVar4) * 0.25 * 1.1 + 1.0 + 32.0,false,8);
  iVar4 = Random(0x10);
  AddShamrock((Background_StPatricks *)this,fVar10,3,(float)iVar4,
              (16.0 - (float)iVar4) * 0.25 * 1.1 + 1.0 + 32.0,false,8);
  iVar4 = Random(0x10);
  AddShamrock((Background_StPatricks *)this,fVar10,4,(float)iVar4,
              (16.0 - (float)iVar4) * 0.25 * 1.1 + 1.0 + 32.0,false,8);
  iVar4 = Random(0x10);
  AddShamrock((Background_StPatricks *)this,fVar10,5,(float)iVar4,
              (16.0 - (float)iVar4) * 0.25 * 1.1 + 1.0 + 32.0,false,8);
  iVar4 = Random(0x10);
                    /* catch() { ... } // from try @ 00b1e1d8 with catch @ 00b1f018 */
                    /* catch() { ... } // from try @ 00b1e1ec with catch @ 00b1f020 */
  AddShamrock((Background_StPatricks *)this,fVar10,6,(float)iVar4,
              (16.0 - (float)iVar4) * 0.25 * 1.1 + 1.0 + 32.0,false,8);
  iVar4 = Random(0x10);
                    /* catch() { ... } // from try @ 00b1e38c with catch @ 00b1f064
                       catch() { ... } // from try @ 00b1e534 with catch @ 00b1f064
                       catch() { ... } // from try @ 00b1e59c with catch @ 00b1f064
                       catch() { ... } // from try @ 00b1e690 with catch @ 00b1f064
                       catch() { ... } // from try @ 00b1e924 with catch @ 00b1f064
                       catch() { ... } // from try @ 00b1e948 with catch @ 00b1f064 */
                    /* catch() { ... } // from try @ 00b1e258 with catch @ 00b1f06c */
                    /* catch() { ... } // from try @ 00b1e26c with catch @ 00b1f074 */
  AddShamrock((Background_StPatricks *)this,fVar10,7,(float)iVar4,
              (16.0 - (float)iVar4) * 0.25 * 1.1 + 1.0 + 32.0,false,8);
  pSVar5 = operator_new(0x70);
  SurfaceAnim::SurfaceAnim(pSVar5);
  *(SurfaceAnim **)(this + 0xe8) = pSVar5;
  *(undefined4 *)(pSVar5 + 0x38) = 2;
  uVar6 = GetApp();
  FUN_010edbf8(&local_1268,"game/cloud.rttex",auStack_1270);
  App::GetSmartFileName(&local_1260,uVar6,&local_1268);
                    /* catch() { ... } // from try @ 00b1e31c with catch @ 00b1f0bc */
  Surface::LoadFile((Surface *)pSVar5,&local_1260,0);
  iVar4 = extraout_w1;
  if ((undefined8 *)(local_1260 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_1260 + -8);
    do {
      iVar3 = *piVar7;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar2) {
        *piVar7 = iVar3 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar3 < 1) {
      operator_delete((undefined8 *)(local_1260 + -0x18));
      iVar4 = extraout_w1_07;
    }
  }
  if ((undefined8 *)(local_1268 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_1268 + -8);
    do {
      iVar3 = *piVar7;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar2) {
        *piVar7 = iVar3 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar3 < 1) {
                    /* catch() { ... } // from try @ 00b1fa2c with catch @ 00b1fbfc */
      operator_delete((undefined8 *)(local_1268 + -0x18));
      iVar4 = extraout_w1_08;
                    /* catch() { ... } // from try @ 00b1fa40 with catch @ 00b1fc04 */
    }
  }
                    /* catch() { ... } // from try @ 00b1e358 with catch @ 00b1f0f4 */
  AddCloud((Background_StPatricks *)this,fVar10,iVar4,800.0,22.5,true);
  AddCloud((Background_StPatricks *)this,fVar10,extraout_w1_00,850.0,20.0,true);
                    /* catch() { ... } // from try @ 00b1e2ac with catch @ 00b1f12c */
                    /* catch() { ... } // from try @ 00b1e2c0 with catch @ 00b1f134 */
                    /* catch() { ... } // from try @ 00b1e2d4 with catch @ 00b1f13c */
  AddCloud((Background_StPatricks *)this,fVar10,extraout_w1_01,900.0,17.5,true);
  AddCloud((Background_StPatricks *)this,fVar10,extraout_w1_02,950.0,15.0,true);
  AddCloud((Background_StPatricks *)this,fVar10,extraout_w1_03,1000.0,12.5,true);
                    /* catch() { ... } // from try @ 00b1e304 with catch @ 00b1f184 */
                    /* catch() { ... } // from try @ 00b1e344 with catch @ 00b1f18c */
                    /* catch() { ... } // from try @ 00b1e908 with catch @ 00b1f194 */
  AddCloud((Background_StPatricks *)this,fVar10,extraout_w1_04,1050.0,10.0,true);
  AddCloud((Background_StPatricks *)this,fVar10,extraout_w1_05,1100.0,7.5,true);
                    /* catch() { ... } // from try @ 00b1e548 with catch @ 00b1f1cc */
  AddCloud((Background_StPatricks *)this,fVar10,extraout_w1_06,1150.0,5.0,true);
                    /* catch() { ... } // from try @ 00b1e56c with catch @ 00b1f1d4 */
  pSVar5 = operator_new(0x70);
  SurfaceAnim::SurfaceAnim(pSVar5);
  *(SurfaceAnim **)(this + 0xf0) = pSVar5;
  *(undefined4 *)(pSVar5 + 0x38) = 2;
  uVar6 = GetApp();
  FUN_010edbf8(&local_1280,"game/sun.rttex",auStack_1288);
  App::GetSmartFileName(&local_1278,uVar6,&local_1280);
                    /* catch() { ... } // from try @ 00b1e3c8 with catch @ 00b1f21c */
                    /* catch() { ... } // from try @ 00b1e3d4 with catch @ 00b1f224 */
  Surface::LoadFile((Surface *)pSVar5,&local_1278,0);
                    /* catch() { ... } // from try @ 00b1e3e8 with catch @ 00b1f22c */
                    /* catch() { ... } // from try @ 00b1e3fc with catch @ 00b1f234 */
  if ((undefined8 *)(local_1278 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_1278 + -8);
    do {
      iVar4 = *piVar7;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar2) {
        *piVar7 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_1278 + -0x18));
    }
  }
                    /* catch() { ... } // from try @ 00b1e410 with catch @ 00b1f23c */
                    /* catch() { ... } // from try @ 00b1e424 with catch @ 00b1f244 */
  if ((undefined8 *)(local_1280 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_1280 + -8);
    do {
      iVar4 = *piVar7;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar2) {
        *piVar7 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_1280 + -0x18));
    }
  }
                    /* catch() { ... } // from try @ 00b1e438 with catch @ 00b1f24c */
  Background_Customizable::RenderObject::RenderObject((RenderObject *)&local_4c0);
  local_4c0 = *(undefined8 *)(this + 0xf0);
                    /* catch() { ... } // from try @ 00b1e450 with catch @ 00b1f254 */
  GetScreenRect();
  local_288 = 0;
  local_290 = 0;
  local_284 = local_128c - local_1294;
  GetScreenRect();
  local_28c = local_12a0 - local_12a8;
  local_4ac = 0;
  local_4ab = 0;
  local_494 = 0;
  local_492 = 0;
  local_493 = 0;
  local_1a8 = 0;
  local_310 = 0;
  local_30c = 0;
  local_4a4 = 0;
  local_4a0 = 0;
  local_4a8 = 0;
  local_19b = 1;
  local_4b8 = local_28c * 0.85;
  local_4b0 = 9999;
  local_4b4 = local_284 * 0.15;
  local_1f8 = 1;
  local_1f4 = 1;
  local_278 = 0;
                    /* catch() { ... } // from try @ 00b1e5d4 with catch @ 00b1f2fc */
                    /* catch() { ... } // from try @ 00b1e5e8 with catch @ 00b1f300 */
                    /* catch() { ... } // from try @ 00b1e60c with catch @ 00b1f308 */
  local_1b0 = 0;
                    /* catch() { ... } // from try @ 00b1e62c with catch @ 00b1f310 */
  local_1f0 = 0;
  local_1ac = 1;
                    /* catch() { ... } // from try @ 00b1e660 with catch @ 00b1f318
                       catch() { ... } // from try @ 00b1e7f0 with catch @ 00b1f318 */
  local_138 = 0;
  local_134 = 0;
                    /* catch() { ... } // from try @ 00b1e80c with catch @ 00b1f320 */
  local_124 = 0;
                    /* catch() { ... } // from try @ 00b1e82c with catch @ 00b1f328 */
  local_390 = fVar10;
  local_38c = fVar10;
  local_1a4 = local_4b8;
  local_1a0 = local_4b4;
  Background_Customizable::RenderObject::RenderObject(aRStack_8e8,(RenderObject *)&local_4c0);
                    /* catch() { ... } // from try @ 00b1e850 with catch @ 00b1f330 */
                    /* catch() { ... } // from try @ 00b1e868 with catch @ 00b1f338 */
  Background_Customizable::AddBackgroundObject(this,aRStack_8e8);
  Background_Customizable::RenderObject::~RenderObject(aRStack_8e8);
  pSVar5 = operator_new(0x70);
  SurfaceAnim::SurfaceAnim(pSVar5);
  *(SurfaceAnim **)(this + 0xf8) = pSVar5;
  *(undefined4 *)(pSVar5 + 0x38) = 2;
  uVar6 = GetApp();
  FUN_010edbf8(&local_12b8,"game/b_skybg.rttex",auStack_12c0);
  App::GetSmartFileName(&local_12b0,uVar6,&local_12b8);
  Surface::LoadFile((Surface *)pSVar5,&local_12b0,0);
  if ((undefined8 *)(local_12b0 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_12b0 + -8);
    do {
      iVar4 = *piVar7;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar2) {
        *piVar7 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_12b0 + -0x18));
    }
  }
  if ((undefined8 *)(local_12b8 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_12b8 + -8);
    do {
      iVar4 = *piVar7;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar2) {
        *piVar7 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_12b8 + -0x18));
    }
  }
  Background_Customizable::RenderObject::RenderObject((RenderObject *)&local_d10);
  local_d10 = *(undefined8 *)(this + 0xf8);
  GetScreenRect();
  local_ad8 = 0;
  local_ae0 = 0;
  local_ad4 = local_12c4 - local_12cc;
  GetScreenRect();
  local_cfc = 0;
  local_cfb = 0;
  local_ce4 = 0;
  local_adc = local_12d8 - local_12e0;
  local_ce2 = 0;
  local_ce3 = 0;
  local_9f8 = 0;
  GetScreenRect();
  iVar4 = *(int *)(*(long *)(this + 0xf8) + 0x28);
  GetScreenRect();
  local_be0 = (local_12e8 - local_12f0) / (float)iVar4;
  local_bdc = (local_12f4 - local_12fc) / (float)*(int *)(*(long *)(this + 0xf8) + 0x2c);
  local_d00 = 99999;
  local_d04 = local_ad4 * 0.6;
  local_b60 = 0;
  local_b5c = 0;
  local_cf4 = 0;
  local_cf0 = 0;
  local_cf8 = 0;
  local_9eb = 1;
  local_a48 = 1;
  local_a44 = 1;
                    /* catch() { ... } // from try @ 00b1e930 with catch @ 00b1f4b4 */
  local_ac8 = 0;
  local_d08 = 0;
  local_9f4 = 0;
  local_a00 = 0;
  local_a40 = 0;
  local_9fc = 1;
  local_988 = 0;
  local_984 = 0;
  local_974 = 0;
  local_920 = 4;
  local_9f0 = local_d04;
                    /* catch() { ... } // from try @ 00b1e69c with catch @ 00b1f4ec */
  Background_Customizable::RenderObject::RenderObject(aRStack_1138,(RenderObject *)&local_d10);
  Background_Customizable::AddBackgroundObject(this,aRStack_1138);
  Background_Customizable::RenderObject::~RenderObject(aRStack_1138);
  Background_Customizable::Init(param_1);
  FUN_010edbf8(&local_1308,"",auStack_1310);
  FUN_010edbf8(&local_1318,"",auStack_1320);
  FUN_010edbf8(&local_1328,"",auStack_1330);
  uVar6 = GetApp();
  FUN_010edbf8(&local_1340,"audio/mp3/paddys_day_loop.mp3",auStack_1348);
  App::GetSmartFileName(&local_1338,uVar6,&local_1340);
  LoopingSound::Init((LoopingSound *)(this + 0x40),&local_1308,&local_1318,&local_1328,&local_1338,0
                    );
  if ((undefined8 *)(local_1338 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_1338 + -8);
    do {
      iVar4 = *piVar7;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar2) {
        *piVar7 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_1338 + -0x18));
    }
  }
  if ((undefined8 *)(local_1340 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_1340 + -8);
    do {
      iVar4 = *piVar7;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar2) {
        *piVar7 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_1340 + -0x18));
    }
  }
  if ((undefined8 *)(local_1328 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_1328 + -8);
    do {
      iVar4 = *piVar7;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar2) {
        *piVar7 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_1328 + -0x18));
                    /* try { // try from 00b1fce4 to 00c1fd1b has its CatchHandler @ 00b1fce4
                       catch() { ... } // from try @ 00b1fce4 with catch @ 00b1fce4
                       catch() { ... } // from try @ 00b202d4 with catch @ 00b1fce4 */
    }
  }
  if ((undefined8 *)(local_1318 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_1318 + -8);
    do {
      iVar4 = *piVar7;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar2) {
        *piVar7 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_1318 + -0x18));
    }
  }
  if ((undefined8 *)(local_1308 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_1308 + -8);
    do {
      iVar4 = *piVar7;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar2) {
        *piVar7 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
                    /* try { // try from 00b1fd1c to 00c1fd2f has its CatchHandler @ 00b20d00 */
      operator_delete((undefined8 *)(local_1308 + -0x18));
    }
  }
  (**(code **)(*(long *)this + 0x38))(0x3f800000,this);
  Background_Customizable::RenderObject::~RenderObject((RenderObject *)&local_d10);
  Background_Customizable::RenderObject::~RenderObject((RenderObject *)&local_4c0);
  return;
}
