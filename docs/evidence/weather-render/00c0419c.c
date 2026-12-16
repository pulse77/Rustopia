/* WARNING: Removing unreachable block (ram,0x00c04e68) */
/* WARNING: Removing unreachable block (ram,0x00c04e28) */
/* WARNING: Removing unreachable block (ram,0x00c04de8) */
/* WARNING: Removing unreachable block (ram,0x00c04da8) */
/* WARNING: Removing unreachable block (ram,0x00c04d68) */
/* WARNING: Removing unreachable block (ram,0x00c04d28) */
/* WARNING: Removing unreachable block (ram,0x00c04ce8) */
/* WARNING: Removing unreachable block (ram,0x00c04ca8) */
/* WARNING: Removing unreachable block (ram,0x00c04c68) */
/* WARNING: Removing unreachable block (ram,0x00c04c88) */
/* WARNING: Removing unreachable block (ram,0x00c04cc8) */
/* WARNING: Removing unreachable block (ram,0x00c04d08) */
/* WARNING: Removing unreachable block (ram,0x00c04d48) */
/* WARNING: Removing unreachable block (ram,0x00c04d88) */
/* WARNING: Removing unreachable block (ram,0x00c04dc8) */
/* WARNING: Removing unreachable block (ram,0x00c04e08) */
/* WARNING: Removing unreachable block (ram,0x00c04e48) */
/* WARNING: Removing unreachable block (ram,0x00c04e88) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Heart::Init(bool) */

void Background_Heart::Init(bool param_1)

{
  char cVar1;
  bool bVar2;
  long lVar3;
  int iVar4;
  int iVar5;
  Background_Customizable *this;
  SurfaceAnim *pSVar6;
  undefined8 uVar7;
  int extraout_w1;
  int extraout_w1_00;
  int extraout_w1_01;
  int extraout_w1_02;
  int extraout_w1_03;
  int extraout_w1_04;
  int extraout_w1_05;
  int extraout_w1_06;
  int *piVar8;
  float fVar9;
  float local_1278;
  float local_1270;
  float local_1264;
  float local_125c;
  float local_1254;
  float local_124c;
  float local_1248;
  float local_1240;
  float local_1238;
  float local_1230;
  float local_1224;
  float local_121c;
  float local_1218;
  float local_1210;
  undefined1 auStack_1208 [8];
  long local_1200;
  long local_11f8;
  undefined1 auStack_11f0 [8];
  long local_11e8;
  long local_11e0;
  undefined1 auStack_11d8 [8];
  long local_11d0;
  long local_11c8;
  undefined1 auStack_11c0 [8];
  long local_11b8;
  long local_11b0;
  undefined1 auStack_11a8 [8];
  long local_11a0;
  long local_1198;
  undefined1 auStack_1190 [8];
  long local_1188;
  long local_1180;
  undefined1 auStack_1178 [8];
  long local_1170;
  long local_1168;
  undefined1 auStack_1160 [8];
  long local_1158;
  long local_1150;
  undefined1 auStack_1148 [8];
  long local_1140;
  long local_1138 [2];
  RenderObject aRStack_1128 [1064];
  undefined8 local_d00;
  float local_cf8;
  float local_cf4;
  undefined4 local_cf0;
  undefined1 local_cec;
  undefined1 local_ceb;
  undefined4 local_ce8;
  undefined4 local_ce4;
  undefined4 local_ce0;
  undefined1 local_cd4;
  undefined1 local_cd3;
  undefined1 local_cd2;
  float local_bd0;
  float local_bcc;
  undefined4 local_b50;
  undefined4 local_b4c;
  undefined4 local_ad0;
  float local_acc;
  undefined4 local_ac8;
  float local_ac4;
  undefined8 local_ab8;
  undefined4 local_a38;
  undefined4 local_a34;
  undefined4 local_a30;
  undefined4 local_9f0;
  undefined4 local_9ec;
  undefined4 local_9e8;
  float local_9e4;
  float local_9e0;
  undefined1 local_9db;
  undefined4 local_978;
  undefined1 local_974;
  undefined1 local_964;
  RenderObject aRStack_8d8 [1064];
  undefined8 local_4b0 [2];
  undefined4 local_4a0;
  float local_380;
  float local_37c;
  undefined4 local_280;
  float local_27c;
  undefined4 local_278;
  float local_274;
  undefined1 local_18b;
  undefined4 local_c0;
  long local_88;

  lVar3 = ___stack_chk_guard;
  this = (Background_Customizable *)(ulong)param_1;
  local_88 = ___stack_chk_guard;
  Background_Customizable::SetBackColor(this,0xcc99ccff);
  pSVar6 = operator_new(0x70);
  SurfaceAnim::SurfaceAnim(pSVar6);
  *(SurfaceAnim **)(this + 0xa0) = pSVar6;
  *(undefined4 *)(pSVar6 + 0x38) = 2;
  uVar7 = GetApp();
  FUN_010edbf8(&local_1140,"game/sun.rttex",auStack_1148);
  App::GetSmartFileName(local_1138,uVar7,&local_1140);
  Surface::LoadFile((Surface *)pSVar6,local_1138,0);
  if ((undefined8 *)(local_1138[0] + -0x18) != &DAT_016128d0) {
                    /* try { // try from 00c049e0 to 00d049f3 has its CatchHandler @ 00c04d28 */
    piVar8 = (int *)(local_1138[0] + -8);
    do {
      iVar4 = *piVar8;
                    /* try { // try from 00c049f4 to 00d049fb has its CatchHandler @ 00c04d30 */
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar2) {
        *piVar8 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
                    /* try { // try from 00c049fc to 00d04a0f has its CatchHandler @ 00c04d38 */
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_1138[0] + -0x18));
    }
  }
  if ((undefined8 *)(local_1140 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_1140 + -8);
                    /* try { // try from 00c04a10 to 00d04a1f has its CatchHandler @ 00c04d40 */
    do {
      iVar4 = *piVar8;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar2) {
        *piVar8 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
                    /* catch() { ... } // from try @ 00c04948 with catch @ 00c04ca0
                       catch() { ... } // from try @ 00c04a94 with catch @ 00c04ca0 */
      operator_delete((undefined8 *)(local_1140 + -0x18));
    }
  }
  pSVar6 = operator_new(0x70);
  SurfaceAnim::SurfaceAnim(pSVar6);
  *(SurfaceAnim **)(this + 0xa8) = pSVar6;
  *(undefined4 *)(pSVar6 + 0x38) = 2;
  uVar7 = GetApp();
  FUN_010edbf8(&local_1158,"game/cloud_red.rttex",auStack_1160);
  App::GetSmartFileName(&local_1150,uVar7,&local_1158);
  Surface::LoadFile((Surface *)pSVar6,&local_1150,0);
  if ((undefined8 *)(local_1150 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_1150 + -8);
    do {
      iVar4 = *piVar8;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar2) {
        *piVar8 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
                    /* catch() { ... } // from try @ 00c04964 with catch @ 00c04cb8 */
    if (iVar4 < 1) {
                    /* catch() { ... } // from try @ 00c04974 with catch @ 00c04cc0 */
      operator_delete((undefined8 *)(local_1150 + -0x18));
    }
  }
  if ((undefined8 *)(local_1158 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_1158 + -8);
    do {
      iVar4 = *piVar8;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar2) {
        *piVar8 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_1158 + -0x18));
    }
  }
  pSVar6 = operator_new(0x70);
  SurfaceAnim::SurfaceAnim(pSVar6);
  *(SurfaceAnim **)(this + 0xb0) = pSVar6;
  *(undefined4 *)(pSVar6 + 0x38) = 2;
  uVar7 = GetApp();
  FUN_010edbf8(&local_1170,"game/a_heartbg.rttex",auStack_1178);
  App::GetSmartFileName(&local_1168,uVar7,&local_1170);
  Surface::LoadFile((Surface *)pSVar6,&local_1168,0);
  if ((undefined8 *)(local_1168 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_1168 + -8);
    do {
      iVar4 = *piVar8;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar2) {
        *piVar8 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_1168 + -0x18));
    }
  }
  if ((undefined8 *)(local_1170 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 00c04a94 to 00d04a9f has its CatchHandler @ 00c04ca0 */
    piVar8 = (int *)(local_1170 + -8);
                    /* try { // try from 00c04aa0 to 00d04f4b has its CatchHandler @ 00c048f4 */
    do {
      iVar4 = *piVar8;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar2) {
        *piVar8 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
                    /* catch() { ... } // from try @ 00c049b8 with catch @ 00c04d18 */
    if (iVar4 < 1) {
                    /* catch() { ... } // from try @ 00c049cc with catch @ 00c04d20 */
      operator_delete((undefined8 *)(local_1170 + -0x18));
    }
  }
  pSVar6 = operator_new(0x70);
  SurfaceAnim::SurfaceAnim(pSVar6);
  *(SurfaceAnim **)(this + 0x120) = pSVar6;
  *(undefined4 *)(pSVar6 + 0x38) = 2;
  uVar7 = GetApp();
  FUN_010edbf8(&local_1188,"game/w_heart_01.rttex",auStack_1190);
  App::GetSmartFileName(&local_1180,uVar7,&local_1188);
  Surface::LoadFile((Surface *)pSVar6,&local_1180,0);
  if ((undefined8 *)(local_1180 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_1180 + -8);
    do {
      iVar4 = *piVar8;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar2) {
        *piVar8 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
                    /* catch() { ... } // from try @ 00c049fc with catch @ 00c04d38 */
    if (iVar4 < 1) {
                    /* catch() { ... } // from try @ 00c04a10 with catch @ 00c04d40 */
      operator_delete((undefined8 *)(local_1180 + -0x18));
    }
  }
  if ((undefined8 *)(local_1188 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_1188 + -8);
    do {
      iVar4 = *piVar8;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar2) {
        *piVar8 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_1188 + -0x18));
    }
  }
  pSVar6 = operator_new(0x70);
  SurfaceAnim::SurfaceAnim(pSVar6);
  *(SurfaceAnim **)(this + 0x128) = pSVar6;
  *(undefined4 *)(pSVar6 + 0x38) = 2;
  uVar7 = GetApp();
  FUN_010edbf8(&local_11a0,"game/w_heart_02.rttex",auStack_11a8);
  App::GetSmartFileName(&local_1198,uVar7,&local_11a0);
  Surface::LoadFile((Surface *)pSVar6,&local_1198,0);
  if ((undefined8 *)(local_1198 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_1198 + -8);
    do {
      iVar4 = *piVar8;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar2) {
        *piVar8 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_1198 + -0x18));
    }
  }
  if ((undefined8 *)(local_11a0 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_11a0 + -8);
    do {
      iVar4 = *piVar8;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar2) {
        *piVar8 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_11a0 + -0x18));
    }
  }
  pSVar6 = operator_new(0x70);
  SurfaceAnim::SurfaceAnim(pSVar6);
  *(SurfaceAnim **)(this + 0x130) = pSVar6;
  *(undefined4 *)(pSVar6 + 0x38) = 2;
  uVar7 = GetApp();
  FUN_010edbf8(&local_11b8,"game/w_heart_03.rttex",auStack_11c0);
  App::GetSmartFileName(&local_11b0,uVar7,&local_11b8);
  Surface::LoadFile((Surface *)pSVar6,&local_11b0,0);
  if ((undefined8 *)(local_11b0 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_11b0 + -8);
    do {
      iVar4 = *piVar8;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar2) {
        *piVar8 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_11b0 + -0x18));
    }
  }
  if ((undefined8 *)(local_11b8 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_11b8 + -8);
    do {
      iVar4 = *piVar8;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar2) {
        *piVar8 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_11b8 + -0x18));
    }
  }
  pSVar6 = operator_new(0x70);
  SurfaceAnim::SurfaceAnim(pSVar6);
  *(SurfaceAnim **)(this + 0x138) = pSVar6;
  *(undefined4 *)(pSVar6 + 0x38) = 2;
  uVar7 = GetApp();
  FUN_010edbf8(&local_11d0,"game/w_heart_04.rttex",auStack_11d8);
  App::GetSmartFileName(&local_11c8,uVar7,&local_11d0);
  Surface::LoadFile((Surface *)pSVar6,&local_11c8,0);
  if ((undefined8 *)(local_11c8 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_11c8 + -8);
    do {
      iVar4 = *piVar8;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar2) {
        *piVar8 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_11c8 + -0x18));
    }
  }
  if ((undefined8 *)(local_11d0 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_11d0 + -8);
    do {
      iVar4 = *piVar8;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar2) {
        *piVar8 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_11d0 + -0x18));
    }
  }
  pSVar6 = operator_new(0x70);
  SurfaceAnim::SurfaceAnim(pSVar6);
  *(SurfaceAnim **)(this + 0x140) = pSVar6;
  *(undefined4 *)(pSVar6 + 0x38) = 2;
  uVar7 = GetApp();
  FUN_010edbf8(&local_11e8,"game/w_heart_05.rttex",auStack_11f0);
  App::GetSmartFileName(&local_11e0,uVar7,&local_11e8);
  Surface::LoadFile((Surface *)pSVar6,&local_11e0,0);
  if ((undefined8 *)(local_11e0 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_11e0 + -8);
    do {
      iVar4 = *piVar8;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar2) {
        *piVar8 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_11e0 + -0x18));
    }
  }
  if ((undefined8 *)(local_11e8 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_11e8 + -8);
    do {
      iVar4 = *piVar8;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar2) {
        *piVar8 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_11e8 + -0x18));
    }
  }
  pSVar6 = operator_new(0x70);
  SurfaceAnim::SurfaceAnim(pSVar6);
  *(SurfaceAnim **)(this + 0x148) = pSVar6;
  *(undefined4 *)(pSVar6 + 0x38) = 2;
  uVar7 = GetApp();
  FUN_010edbf8(&local_1200,"game/w_heart_06.rttex",auStack_1208);
  App::GetSmartFileName(&local_11f8,uVar7,&local_1200);
  Surface::LoadFile((Surface *)pSVar6,&local_11f8,0);
  if ((undefined8 *)(local_11f8 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_11f8 + -8);
    do {
      iVar4 = *piVar8;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar2) {
        *piVar8 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_11f8 + -0x18));
    }
  }
  if ((undefined8 *)(local_1200 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_1200 + -8);
    do {
      iVar4 = *piVar8;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar2) {
        *piVar8 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_1200 + -0x18));
    }
  }
  GetScreenRect();
  Background_Customizable::RenderObject::RenderObject((RenderObject *)local_4b0);
  local_4b0[0] = *(undefined8 *)(this + 0xb0);
  GetScreenRect();
  local_278 = 0;
  local_280 = 0;
  local_274 = local_121c - local_1224;
  GetScreenRect();
  local_27c = local_1230 - local_1238;
  GetScreenRect();
  iVar4 = *(int *)(*(long *)(this + 0xb0) + 0x28);
  GetScreenRect();
  local_380 = (local_1240 - local_1248) / (float)iVar4;
  local_37c = (local_124c - local_1254) / (float)*(int *)(*(long *)(this + 0xb0) + 0x2c);
  local_4a0 = 1000;
  local_18b = 1;
  local_c0 = 0;
  Background_Customizable::RenderObject::RenderObject(aRStack_8d8,(RenderObject *)local_4b0);
  Background_Customizable::AddBackgroundObject(this,aRStack_8d8);
  Background_Customizable::RenderObject::~RenderObject(aRStack_8d8);
  Background_Customizable::RenderObject::RenderObject((RenderObject *)&local_d00);
  local_d00 = *(undefined8 *)(this + 0xa0);
  GetScreenRect();
  local_ac8 = 0;
  local_ad0 = 0;
  local_ac4 = local_125c - local_1264;
  GetScreenRect();
  fVar9 = (local_1210 - local_1218) * 0.0009765625;
  local_acc = local_1270 - local_1278;
  local_cf8 = local_acc * 0.75;
  local_cf4 = local_ac4 * 0.98;
  local_cec = 0;
  local_ceb = 0;
  local_cd4 = 0;
  local_cd2 = 0;
  local_cd3 = 0;
  local_9e8 = 0;
  local_b50 = 0;
  local_b4c = 0;
  local_ce4 = 0;
  local_ce0 = 0;
  local_ce8 = 0;
  local_9db = 1;
  local_cf0 = 1000;
  local_a38 = 1;
  local_a34 = 1;
  local_ab8 = 0;
  local_9f0 = 0;
  local_a30 = 0;
  local_9ec = 1;
  local_978 = 0;
  local_974 = 0;
  local_964 = 0;
  local_bd0 = fVar9;
  local_bcc = fVar9;
  local_9e4 = local_cf8;
  local_9e0 = local_cf4;
  Background_Customizable::RenderObject::RenderObject(aRStack_1128,(RenderObject *)&local_d00);
  Background_Customizable::AddBackgroundObject(this,aRStack_1128);
  Background_Customizable::RenderObject::~RenderObject(aRStack_1128);
  iVar4 = Random(0x10);
  AddCloud((Background_Heart *)this,fVar9,extraout_w1,(float)iVar4,(16.0 - (float)iVar4) + 1.0,true)
  ;
  iVar4 = Random(0x10);
  AddCloud((Background_Heart *)this,fVar9,extraout_w1_00,(float)iVar4,(16.0 - (float)iVar4) + 1.0,
           true);
  iVar4 = Random(0x10);
  AddCloud((Background_Heart *)this,fVar9,extraout_w1_01,(float)iVar4,(16.0 - (float)iVar4) + 1.0,
           true);
  iVar4 = Random(0x10);
  AddCloud((Background_Heart *)this,fVar9,extraout_w1_02,(float)iVar4,(16.0 - (float)iVar4) + 1.0,
           true);
  iVar4 = Random(0x10);
  AddCloud((Background_Heart *)this,fVar9,extraout_w1_03,(float)iVar4,(16.0 - (float)iVar4) + 1.0,
           true);
  iVar4 = Random(0x10);
  AddCloud((Background_Heart *)this,fVar9,extraout_w1_04,(float)iVar4,(16.0 - (float)iVar4) + 1.0,
           true);
                    /* try { // try from 00c048f4 to 00d04937 has its CatchHandler @ 00c048f4
                       catch() { ... } // from try @ 00c048f4 with catch @ 00c048f4
                       catch() { ... } // from try @ 00c04aa0 with catch @ 00c048f4 */
  iVar4 = Random(0x10);
  AddCloud((Background_Heart *)this,fVar9,extraout_w1_05,(float)iVar4,(16.0 - (float)iVar4) + 1.0,
           true);
  iVar4 = Random(0x10);
                    /* try { // try from 00c04938 to 00d0493f has its CatchHandler @ 00c04ca8 */
  AddCloud((Background_Heart *)this,fVar9,extraout_w1_06,(float)iVar4,(16.0 - (float)iVar4) + 1.0,
           true);
                    /* try { // try from 00c04948 to 00d0494f has its CatchHandler @ 00c04ca0 */
  iVar4 = 0;
                    /* try { // try from 00c04950 to 00d04963 has its CatchHandler @ 00c04cb0 */
  do {
    iVar5 = Random(0x40);
                    /* try { // try from 00c04964 to 00d04973 has its CatchHandler @ 00c04cb8 */
                    /* try { // try from 00c04974 to 00d04983 has its CatchHandler @ 00c04cc0 */
    AddHeart((Background_Heart *)this,fVar9,iVar4,(float)iVar5,
             (64.0 - (float)iVar5) * 0.25 + 1.0 + 32.0,false);
    iVar4 = iVar4 + 1;
  } while (iVar4 < 0x40);
  Background_Customizable::Init(param_1);
  Background_Customizable::RenderObject::~RenderObject((RenderObject *)&local_d00);
  Background_Customizable::RenderObject::~RenderObject((RenderObject *)local_4b0);
  if (lVar3 != local_88) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
                    /* try { // try from 00c049b8 to 00d049cb has its CatchHandler @ 00c04d18 */
                    /* try { // try from 00c049cc to 00d049df has its CatchHandler @ 00c04d20 */
  return;
}
