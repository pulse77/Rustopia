/* WARNING: Removing unreachable block (ram,0x00b10eec) */
/* WARNING: Removing unreachable block (ram,0x00b10eac) */
/* WARNING: Removing unreachable block (ram,0x00b10e6c) */
/* WARNING: Removing unreachable block (ram,0x00b10e2c) */
/* WARNING: Removing unreachable block (ram,0x00b10dec) */
/* WARNING: Removing unreachable block (ram,0x00b10dac) */
/* WARNING: Removing unreachable block (ram,0x00b10d6c) */
/* WARNING: Removing unreachable block (ram,0x00b10d2c) */
/* WARNING: Removing unreachable block (ram,0x00b10d4c) */
/* WARNING: Removing unreachable block (ram,0x00b10d8c) */
/* WARNING: Removing unreachable block (ram,0x00b10dcc) */
/* WARNING: Removing unreachable block (ram,0x00b10e0c) */
/* WARNING: Removing unreachable block (ram,0x00b10e4c) */
/* WARNING: Removing unreachable block (ram,0x00b10e8c) */
/* WARNING: Removing unreachable block (ram,0x00b10ecc) */
/* WARNING: Removing unreachable block (ram,0x00b10f0c) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_BalloonWarz::Init(bool) */

void Background_BalloonWarz::Init(bool param_1)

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
  float local_9d0;
  float local_9c8;
  float local_9bc;
  float local_9b4;
  float local_9b0;
  float local_9a8;
  undefined1 auStack_9a0 [8];
  long local_998;
  long local_990;
  undefined1 auStack_988 [8];
  long local_980;
  long local_978;
  undefined1 auStack_970 [8];
  long local_968;
  long local_960;
  undefined1 auStack_958 [8];
  long local_950;
  long local_948;
  undefined1 auStack_940 [8];
  long local_938;
  long local_930;
  undefined1 auStack_928 [8];
  long local_920;
  long local_918;
  undefined1 auStack_910 [8];
  long local_908;
  long local_900;
  undefined1 auStack_8f8 [8];
  long local_8f0;
  long local_8e8 [2];
  RenderObject aRStack_8d8 [1064];
  undefined8 local_4b0;
  float local_4a8;
  float local_4a4;
  undefined4 local_4a0;
  undefined1 local_49c;
  undefined1 local_49b;
  undefined4 local_498;
  undefined4 local_494;
  undefined4 local_490;
  undefined1 local_484;
  undefined1 local_483;
  undefined1 local_482;
  float local_380;
  float local_37c;
  undefined4 local_300;
  undefined4 local_2fc;
  undefined4 local_280;
  float local_27c;
  undefined4 local_278;
  float local_274;
  undefined8 local_268;
  undefined4 local_1e8;
  undefined4 local_1e4;
  undefined4 local_1e0;
  undefined4 local_1a0;
  undefined4 local_19c;
  undefined4 local_198;
  float local_194;
  float local_190;
  undefined1 local_18b;
  undefined4 local_128;
  undefined1 local_124;
  undefined1 local_114;
  long local_88;

  lVar3 = ___stack_chk_guard;
  this = (Background_Customizable *)(ulong)param_1;
                    /* try { // try from 00b10414 to 00c10423 has its CatchHandler @ 00b10a28 */
  local_88 = ___stack_chk_guard;
                    /* try { // try from 00b10444 to 00c10457 has its CatchHandler @ 00b10a60 */
  Background_Customizable::SetBackColor(this,0xffdf80ff);
  pSVar6 = operator_new(0x70);
                    /* try { // try from 00b10458 to 00c10463 has its CatchHandler @ 00b10a68 */
  SurfaceAnim::SurfaceAnim(pSVar6);
                    /* try { // try from 00b10464 to 00c104ff has its CatchHandler @ 00b1038c */
  *(SurfaceAnim **)(this + 0xa0) = pSVar6;
  *(undefined4 *)(pSVar6 + 0x38) = 2;
  uVar7 = GetApp();
  FUN_010edbf8(&local_8f0,"game/sun.rttex",auStack_8f8);
  App::GetSmartFileName(local_8e8,uVar7,&local_8f0);
  Surface::LoadFile((Surface *)pSVar6,local_8e8,0);
  if ((undefined8 *)(local_8e8[0] + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_8e8[0] + -8);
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
      operator_delete((undefined8 *)(local_8e8[0] + -0x18));
    }
  }
  if ((undefined8 *)(local_8f0 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_8f0 + -8);
    do {
                    /* catch() { ... } // from try @ 00b1059c with catch @ 00b10b20 */
      iVar4 = *piVar8;
                    /* catch() { ... } // from try @ 00b105b0 with catch @ 00b10b28 */
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar2) {
        *piVar8 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
                    /* try { // try from 00b10d64 to 00c10d77 has its CatchHandler @ 00b11644 */
      operator_delete((undefined8 *)(local_8f0 + -0x18));
    }
  }
  pSVar6 = operator_new(0x70);
  SurfaceAnim::SurfaceAnim(pSVar6);
  *(SurfaceAnim **)(this + 0xa8) = pSVar6;
  *(undefined4 *)(pSVar6 + 0x38) = 2;
  uVar7 = GetApp();
                    /* try { // try from 00b10500 to 00c10513 has its CatchHandler @ 00b10aa0 */
  FUN_010edbf8(&local_908,"game/cloud.rttex",auStack_910);
                    /* try { // try from 00b10514 to 00c1052f has its CatchHandler @ 00b10aa8 */
  App::GetSmartFileName(&local_900,uVar7,&local_908);
  Surface::LoadFile((Surface *)pSVar6,&local_900,0);
                    /* try { // try from 00b10530 to 00c1054b has its CatchHandler @ 00b1038c */
  if ((undefined8 *)(local_900 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_900 + -8);
    do {
      iVar4 = *piVar8;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar2) {
        *piVar8 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
                    /* try { // try from 00b10d78 to 00c10d87 has its CatchHandler @ 00b11728 */
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_900 + -0x18));
                    /* try { // try from 00b10d88 to 00c10d93 has its CatchHandler @ 00b11730 */
    }
  }
  if ((undefined8 *)(local_908 + -0x18) != &DAT_016128d0) {
                    /* catch() { ... } // from try @ 00b105cc with catch @ 00b10b60 */
    piVar8 = (int *)(local_908 + -8);
    do {
                    /* catch() { ... } // from try @ 00b105e0 with catch @ 00b10b68 */
      iVar4 = *piVar8;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar2) {
        *piVar8 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_908 + -0x18));
    }
  }
                    /* try { // try from 00b1054c to 00c1055f has its CatchHandler @ 00b10ae0 */
  pSVar6 = operator_new(0x70);
  SurfaceAnim::SurfaceAnim(pSVar6);
  *(SurfaceAnim **)(this + 0x120) = pSVar6;
                    /* try { // try from 00b10560 to 00c1056f has its CatchHandler @ 00b10ae8 */
  *(undefined4 *)(pSVar6 + 0x38) = 2;
  uVar7 = GetApp();
                    /* try { // try from 00b10570 to 00c1059b has its CatchHandler @ 00b1038c */
  FUN_010edbf8(&local_920,"game/Balloon_01.rttex",auStack_928);
  App::GetSmartFileName(&local_918,uVar7,&local_920);
                    /* try { // try from 00b1059c to 00c105af has its CatchHandler @ 00b10b20 */
  Surface::LoadFile((Surface *)pSVar6,&local_918,0);
  if ((undefined8 *)(local_918 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_918 + -8);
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
      operator_delete((undefined8 *)(local_918 + -0x18));
    }
  }
                    /* try { // try from 00b105b0 to 00c105bb has its CatchHandler @ 00b10b28 */
  if ((undefined8 *)(local_920 + -0x18) != &DAT_016128d0) {
                    /* catch() { ... } // from try @ 00b10624 with catch @ 00b10ba0 */
                    /* catch() { ... } // from try @ 00b10638 with catch @ 00b10ba8 */
    piVar8 = (int *)(local_920 + -8);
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
      operator_delete((undefined8 *)(local_920 + -0x18));
    }
  }
  pSVar6 = operator_new(0x70);
                    /* try { // try from 00b105cc to 00c105df has its CatchHandler @ 00b10b60 */
  SurfaceAnim::SurfaceAnim(pSVar6);
  *(SurfaceAnim **)(this + 0x128) = pSVar6;
  *(undefined4 *)(pSVar6 + 0x38) = 2;
  uVar7 = GetApp();
                    /* try { // try from 00b105e0 to 00c105ef has its CatchHandler @ 00b10b68 */
                    /* try { // try from 00b105f0 to 00c10623 has its CatchHandler @ 00b1038c */
  FUN_010edbf8(&local_938,"game/Balloon_02.rttex",auStack_940);
  App::GetSmartFileName(&local_930,uVar7,&local_938);
  Surface::LoadFile((Surface *)pSVar6,&local_930,0);
                    /* try { // try from 00b10624 to 00c10637 has its CatchHandler @ 00b10ba0 */
  if ((undefined8 *)(local_930 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_930 + -8);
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
      operator_delete((undefined8 *)(local_930 + -0x18));
    }
  }
  if ((undefined8 *)(local_938 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_938 + -8);
                    /* catch() { ... } // from try @ 00b1067c with catch @ 00b10bf4 */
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
                    /* try { // try from 00b10e20 to 00c10e33 has its CatchHandler @ 00b11778 */
      operator_delete((undefined8 *)(local_938 + -0x18));
    }
  }
                    /* try { // try from 00b10638 to 00c10647 has its CatchHandler @ 00b10ba8 */
  pSVar6 = operator_new(0x70);
  SurfaceAnim::SurfaceAnim(pSVar6);
                    /* try { // try from 00b10648 to 00c1067b has its CatchHandler @ 00b1038c */
  *(SurfaceAnim **)(this + 0x130) = pSVar6;
  *(undefined4 *)(pSVar6 + 0x38) = 2;
  uVar7 = GetApp();
  FUN_010edbf8(&local_950,"game/Balloon_03.rttex",auStack_958);
                    /* try { // try from 00b1067c to 00c1068f has its CatchHandler @ 00b10bf4 */
  App::GetSmartFileName(&local_948,uVar7,&local_950);
  Surface::LoadFile((Surface *)pSVar6,&local_948,0);
                    /* try { // try from 00b10690 to 00c106af has its CatchHandler @ 00b109e8 */
  if ((undefined8 *)(local_948 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 00b10c0c to 00c10c43 has its CatchHandler @ 00b10c0c
                       catch() { ... } // from try @ 00b10c0c with catch @ 00b10c0c
                       catch() { ... } // from try @ 00b10fcc with catch @ 00b10c0c */
    piVar8 = (int *)(local_948 + -8);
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
                    /* try { // try from 00b10e44 to 00c10e57 has its CatchHandler @ 00b11788 */
      operator_delete((undefined8 *)(local_948 + -0x18));
    }
  }
  if ((undefined8 *)(local_950 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_950 + -8);
    do {
      iVar4 = *piVar8;
                    /* try { // try from 00b10c44 to 00c10c57 has its CatchHandler @ 00b116d0 */
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar2) {
        *piVar8 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_950 + -0x18));
    }
  }
                    /* try { // try from 00b106b0 to 00c10c0b has its CatchHandler @ 00b1038c */
  pSVar6 = operator_new(0x70);
  SurfaceAnim::SurfaceAnim(pSVar6);
  *(SurfaceAnim **)(this + 0x138) = pSVar6;
  *(undefined4 *)(pSVar6 + 0x38) = 2;
  uVar7 = GetApp();
  FUN_010edbf8(&local_968,"game/Balloon_04.rttex",auStack_970);
  App::GetSmartFileName(&local_960,uVar7,&local_968);
  Surface::LoadFile((Surface *)pSVar6,&local_960,0);
  if ((undefined8 *)(local_960 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 00b10c5c to 00c10c73 has its CatchHandler @ 00b1164c */
    piVar8 = (int *)(local_960 + -8);
    do {
      iVar4 = *piVar8;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar2) {
        *piVar8 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
                    /* try { // try from 00b10e78 to 00c10eb7 has its CatchHandler @ 00b11644 */
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_960 + -0x18));
    }
  }
  if ((undefined8 *)(local_968 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_968 + -8);
    do {
      iVar4 = *piVar8;
                    /* try { // try from 00b10c8c to 00c10c9f has its CatchHandler @ 00b116d8 */
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar2) {
        *piVar8 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_968 + -0x18));
    }
  }
  pSVar6 = operator_new(0x70);
  SurfaceAnim::SurfaceAnim(pSVar6);
  *(SurfaceAnim **)(this + 0x140) = pSVar6;
  *(undefined4 *)(pSVar6 + 0x38) = 2;
  uVar7 = GetApp();
  FUN_010edbf8(&local_980,"game/Balloon_05.rttex",auStack_988);
  App::GetSmartFileName(&local_978,uVar7,&local_980);
  Surface::LoadFile((Surface *)pSVar6,&local_978,0);
  if ((undefined8 *)(local_978 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 00b10ca0 to 00c10cb7 has its CatchHandler @ 00b1168c */
    piVar8 = (int *)(local_978 + -8);
    do {
      iVar4 = *piVar8;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar2) {
        *piVar8 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
                    /* try { // try from 00b10eb8 to 00c10ecb has its CatchHandler @ 00b117d0 */
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_978 + -0x18));
    }
  }
  if ((undefined8 *)(local_980 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_980 + -8);
                    /* try { // try from 00b10ccc to 00c10cdf has its CatchHandler @ 00b116e0 */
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
      operator_delete((undefined8 *)(local_980 + -0x18));
    }
  }
  pSVar6 = operator_new(0x70);
  SurfaceAnim::SurfaceAnim(pSVar6);
  *(SurfaceAnim **)(this + 0x148) = pSVar6;
  *(undefined4 *)(pSVar6 + 0x38) = 2;
  uVar7 = GetApp();
  FUN_010edbf8(&local_998,"game/Balloon_06.rttex",auStack_9a0);
  App::GetSmartFileName(&local_990,uVar7,&local_998);
  Surface::LoadFile((Surface *)pSVar6,&local_990,0);
  if ((undefined8 *)(local_990 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_990 + -8);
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
      operator_delete((undefined8 *)(local_990 + -0x18));
    }
  }
  if ((undefined8 *)(local_998 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_998 + -8);
    do {
                    /* try { // try from 00b10d18 to 00c10d23 has its CatchHandler @ 00b11818 */
      iVar4 = *piVar8;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar2) {
        *piVar8 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
                    /* try { // try from 00b10f18 to 00c10f23 has its CatchHandler @ 00b11858 */
    if (iVar4 < 1) {
                    /* try { // try from 00b10f24 to 00c10f37 has its CatchHandler @ 00b11860 */
      operator_delete((undefined8 *)(local_998 + -0x18));
    }
  }
  GetScreenRect();
  Background_Customizable::RenderObject::RenderObject((RenderObject *)&local_4b0);
  local_4b0 = *(undefined8 *)(this + 0xa0);
  GetScreenRect();
  local_278 = 0;
  local_280 = 0;
  local_274 = local_9b4 - local_9bc;
  GetScreenRect();
  fVar9 = (local_9a8 - local_9b0) * 0.0009765625;
  local_27c = local_9c8 - local_9d0;
  local_4a8 = local_27c * 0.75;
  local_4a4 = local_274 * 0.25;
  local_49c = 0;
  local_49b = 0;
  local_484 = 0;
  local_482 = 0;
  local_483 = 0;
  local_198 = 0;
  local_300 = 0;
  local_2fc = 0;
  local_494 = 0;
  local_490 = 0;
  local_498 = 0;
  local_18b = 1;
  local_4a0 = 1000;
  local_1e8 = 1;
  local_1e4 = 1;
  local_268 = 0;
  local_1a0 = 0;
  local_1e0 = 0;
  local_19c = 1;
  local_128 = 0;
  local_124 = 0;
  local_114 = 0;
  local_380 = fVar9;
  local_37c = fVar9;
  local_194 = local_4a8;
  local_190 = local_4a4;
  Background_Customizable::RenderObject::RenderObject(aRStack_8d8,(RenderObject *)&local_4b0);
  Background_Customizable::AddBackgroundObject(this,aRStack_8d8);
  Background_Customizable::RenderObject::~RenderObject(aRStack_8d8);
  iVar4 = Random(0x10);
  AddCloud((Background_BalloonWarz *)this,fVar9,extraout_w1,(float)iVar4,(16.0 - (float)iVar4) + 1.0
           ,true);
  iVar4 = Random(0x10);
  AddCloud((Background_BalloonWarz *)this,fVar9,extraout_w1_00,(float)iVar4,
           (16.0 - (float)iVar4) + 1.0,true);
  iVar4 = Random(0x10);
                    /* catch() { ... } // from try @ 00b103c0 with catch @ 00b1099c */
  AddCloud((Background_BalloonWarz *)this,fVar9,extraout_w1_01,(float)iVar4,
           (16.0 - (float)iVar4) + 1.0,true);
                    /* catch() { ... } // from try @ 00b103d4 with catch @ 00b109a4 */
  iVar4 = Random(0x10);
  AddCloud((Background_BalloonWarz *)this,fVar9,extraout_w1_02,(float)iVar4,
           (16.0 - (float)iVar4) + 1.0,true);
  iVar4 = Random(0x10);
  AddCloud((Background_BalloonWarz *)this,fVar9,extraout_w1_03,(float)iVar4,
           (16.0 - (float)iVar4) + 1.0,true);
                    /* catch() { ... } // from try @ 00b10690 with catch @ 00b109e8 */
  iVar4 = Random(0x10);
  AddCloud((Background_BalloonWarz *)this,fVar9,extraout_w1_04,(float)iVar4,
           (16.0 - (float)iVar4) + 1.0,true);
  iVar4 = Random(0x10);
                    /* catch() { ... } // from try @ 00b10400 with catch @ 00b10a20 */
                    /* catch() { ... } // from try @ 00b10414 with catch @ 00b10a28 */
  AddCloud((Background_BalloonWarz *)this,fVar9,extraout_w1_05,(float)iVar4,
           (16.0 - (float)iVar4) + 1.0,true);
  iVar4 = Random(0x10);
  AddCloud((Background_BalloonWarz *)this,fVar9,extraout_w1_06,(float)iVar4,
           (16.0 - (float)iVar4) + 1.0,true);
                    /* catch() { ... } // from try @ 00b10444 with catch @ 00b10a60 */
  iVar4 = 0;
  do {
                    /* catch() { ... } // from try @ 00b10458 with catch @ 00b10a68 */
    iVar5 = Random(0x40);
    AddBalloon((Background_BalloonWarz *)this,fVar9,iVar4,(float)iVar5,
               (64.0 - (float)iVar5) * 0.25 + 1.0 + 32.0,false);
    iVar4 = iVar4 + 1;
                    /* catch() { ... } // from try @ 00b10500 with catch @ 00b10aa0 */
  } while (iVar4 < 0x40);
                    /* catch() { ... } // from try @ 00b10514 with catch @ 00b10aa8 */
  Background_Customizable::Init(param_1);
  Background_Customizable::RenderObject::~RenderObject((RenderObject *)&local_4b0);
  if (lVar3 != local_88) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
                    /* catch() { ... } // from try @ 00b1054c with catch @ 00b10ae0 */
                    /* catch() { ... } // from try @ 00b10560 with catch @ 00b10ae8 */
  return;
}
