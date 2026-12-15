/* WARNING: Removing unreachable block (ram,0x00c06000) */
/* WARNING: Removing unreachable block (ram,0x00c05fc0) */
/* WARNING: Removing unreachable block (ram,0x00c05f80) */
/* WARNING: Removing unreachable block (ram,0x00c05f40) */
/* WARNING: Removing unreachable block (ram,0x00c05f00) */
/* WARNING: Removing unreachable block (ram,0x00c05f20) */
/* WARNING: Removing unreachable block (ram,0x00c05f60) */
/* WARNING: Removing unreachable block (ram,0x00c05fa0) */
/* WARNING: Removing unreachable block (ram,0x00c05fe0) */
/* WARNING: Removing unreachable block (ram,0x00c062b8) */
/* Background_Volcano::Init(bool) */

void Background_Volcano::Init(bool param_1)

{
  char cVar1;
  bool bVar2;
  int iVar3;
  Background_Customizable *this;
  SurfaceAnim *pSVar4;
  undefined8 uVar5;
  long lVar6;
  int *piVar7;
  int iVar8;
  code *pcVar9;
  float fVar10;
  undefined4 uVar11;
  float fVar12;
  float fVar13;
  float local_16b8;
  float local_16b0;
  float local_16a4;
  float local_169c;
  undefined1 auStack_1698 [8];
  long local_1690;
  long local_1688;
  float local_1680;
  float local_1678;
  float local_1670;
  float local_1668;
  float local_165c;
  float local_1654;
  undefined1 auStack_1650 [8];
  long local_1648;
  long local_1640;
  float local_1634;
  float local_162c;
  undefined4 local_1628;
  float local_1624;
  undefined1 auStack_1620 [8];
  long local_1618;
  float local_160c;
  float local_1604;
  undefined4 local_1600;
  float local_15fc;
  undefined1 auStack_15f8 [8];
  long local_15f0;
  float local_15e4;
  float local_15dc;
  undefined4 local_15d8;
  float local_15d4;
  undefined1 auStack_15d0 [8];
  long local_15c8;
  float local_15bc;
  float local_15b4;
  undefined4 local_15b0;
  float local_15ac;
  undefined1 auStack_15a8 [8];
  long local_15a0;
  undefined1 auStack_1598 [8];
  long local_1590;
  float local_1588;
  float local_1580;
  RenderObject aRStack_1570 [1064];
  RenderObject aRStack_1148 [1064];
  undefined8 local_d20;
  undefined4 local_d18;
  undefined4 local_d14;
  int local_d10;
  undefined1 local_d0c;
  undefined4 local_d08;
  undefined1 local_cf4;
  undefined1 local_cf3;
  undefined1 local_cf2;
  float local_cf0;
  float local_cec;
  float local_c70;
  float local_c6c;
  float local_bf0;
  float local_bec;
  float local_af0;
  float local_aec;
  float local_ae8;
  float local_ae4;
  undefined8 local_ad8;
  undefined4 local_a58;
  undefined4 local_a54;
  undefined4 local_a04;
  undefined4 local_a00;
  undefined1 local_9fb;
  undefined1 local_9eb;
  undefined4 local_9d8;
  undefined4 local_974;
  RenderObject aRStack_8f8 [1064];
  long local_4d0;
  undefined4 local_4c8;
  undefined4 local_4c4;
  undefined4 local_4c0;
  undefined1 local_4bc;
  undefined1 local_4bb;
  undefined4 local_4b8;
  undefined1 local_4a2;
  float local_3a0;
  float local_39c;
  float local_2a0;
  float local_29c;
  undefined4 local_298;
  float local_294;
  undefined4 local_1b4;
  undefined4 local_1b0;
  undefined1 local_1ab;
  undefined4 local_e0;
  undefined4 local_c4;
  float local_c0;

  this = (Background_Customizable *)(ulong)param_1;
                    /* try { // try from 00c05680 to 00d0568b has its CatchHandler @ 00c05a98 */
                    /* try { // try from 00c056b0 to 00d056b7 has its CatchHandler @ 00c059d4 */
                    /* try { // try from 00c056b8 to 00d056cb has its CatchHandler @ 00c05ae0 */
                    /* try { // try from 00c056cc to 00d056db has its CatchHandler @ 00c05ae8 */
  Background_Customizable::SetBackColor(this,0xf28224ff);
  GetScreenRect();
                    /* try { // try from 00c056e0 to 00d056eb has its CatchHandler @ 00c05af0 */
  pcVar9 = *(code **)(*(long *)this + 0x48);
  FUN_010edbf8(&local_1590,"game/mtn_skybg.rttex",auStack_1598);
  fVar13 = (local_1580 - local_1588) * 0.0009765625;
                    /* try { // try from 00c05714 to 00d0571b has its CatchHandler @ 00c059d4 */
                    /* try { // try from 00c0571c to 00d0572f has its CatchHandler @ 00c05b38 */
  (*pcVar9)(fVar13,0x3f800000,this,0,&local_1590);
                    /* try { // try from 00c05730 to 00d0573f has its CatchHandler @ 00c05b40 */
  if ((undefined8 *)(local_1590 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_1590 + -8);
    do {
      iVar8 = *piVar7;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar2) {
        *piVar7 = iVar8 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar8 < 1) {
      operator_delete((undefined8 *)(local_1590 + -0x18));
    }
  }
                    /* try { // try from 00c05740 to 00d0574f has its CatchHandler @ 00c05b48 */
  pcVar9 = *(code **)(*(long *)this + 0x40);
  FUN_010edbf8(&local_15a0,"game/mtn_vulbg1.rttex",auStack_15a8);
  GetScreenRect();
  local_15b0 = 0;
  local_15ac = (local_15b4 - local_15bc) * (float)0x3f666666;
                    /* try { // try from 00c0577c to 00d0578b has its CatchHandler @ 00c059d4 */
                    /* try { // try from 00c0578c to 00d05ce7 has its CatchHandler @ 00c05538 */
  (*pcVar9)(fVar13,0x41a00000,this,1000,1,&local_15a0,0xffffffff,&local_15b0,0);
  if ((undefined8 *)(local_15a0 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_15a0 + -8);
    do {
      iVar8 = *piVar7;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar2) {
        *piVar7 = iVar8 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar8 < 1) {
      operator_delete((undefined8 *)(local_15a0 + -0x18));
    }
  }
  pcVar9 = *(code **)(*(long *)this + 0x40);
  FUN_010edbf8(&local_15c8,"game/mtn_vulbg2.rttex",auStack_15d0);
  GetScreenRect();
  local_15d8 = 0;
  local_15d4 = (local_15dc - local_15e4) * (float)0x3f666666;
  (*pcVar9)(fVar13,0x41f00000,this,900,2,&local_15c8,0xffffffff,&local_15d8,0);
  if ((undefined8 *)(local_15c8 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_15c8 + -8);
    do {
      iVar8 = *piVar7;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar2) {
        *piVar7 = iVar8 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar8 < 1) {
      operator_delete((undefined8 *)(local_15c8 + -0x18));
    }
  }
  pcVar9 = *(code **)(*(long *)this + 0x40);
  FUN_010edbf8(&local_15f0,"game/mtn_vulbg3.rttex",auStack_15f8);
  GetScreenRect();
  local_1600 = 0;
  local_15fc = (local_1604 - local_160c) * 1.15;
  (*pcVar9)(fVar13,this,800,3,&local_15f0,0xffffffff,&local_1600,0);
  if ((undefined8 *)(local_15f0 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_15f0 + -8);
    do {
      iVar8 = *piVar7;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar2) {
        *piVar7 = iVar8 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar8 < 1) {
      operator_delete((undefined8 *)(local_15f0 + -0x18));
    }
  }
  pcVar9 = *(code **)(*(long *)this + 0x40);
  FUN_010edbf8(&local_1618,"game/mtn_vulbg4.rttex",auStack_1620);
  GetScreenRect();
  local_1628 = 0;
  local_1624 = (local_162c - local_1634) * 1.1;
  (*pcVar9)(fVar13,0x428c0000,this,700,4,&local_1618,0xffffffff,&local_1628,0);
  if ((undefined8 *)(local_1618 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_1618 + -8);
    do {
      iVar8 = *piVar7;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar2) {
        *piVar7 = iVar8 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar8 < 1) {
      operator_delete((undefined8 *)(local_1618 + -0x18));
    }
  }
  pSVar4 = operator_new(0x70);
  SurfaceAnim::SurfaceAnim(pSVar4);
  *(SurfaceAnim **)(this + 0x1a0) = pSVar4;
  *(undefined4 *)(pSVar4 + 0x38) = 2;
  uVar5 = GetApp();
  FUN_010edbf8(&local_1648,"game/mtn_clouds1.rttex",auStack_1650);
  App::GetSmartFileName(&local_1640,uVar5,&local_1648);
  Surface::LoadFile((Surface *)pSVar4,&local_1640,0);
  if ((undefined8 *)(local_1640 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_1640 + -8);
    do {
      iVar8 = *piVar7;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar2) {
        *piVar7 = iVar8 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar8 < 1) {
      operator_delete((undefined8 *)(local_1640 + -0x18));
    }
  }
  if ((undefined8 *)(local_1648 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_1648 + -8);
    do {
      iVar8 = *piVar7;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar2) {
        *piVar7 = iVar8 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar8 < 1) {
      operator_delete((undefined8 *)(local_1648 + -0x18));
    }
  }
  Background_Customizable::RenderObject::RenderObject((RenderObject *)&local_4d0);
  local_4d0 = *(long *)(this + 0x1a0);
  GetScreenRect();
  local_298 = 0;
  local_294 = local_1654 - local_165c;
                    /* catch() { ... } // from try @ 00c05598 with catch @ 00c059d4
                       catch() { ... } // from try @ 00c055e8 with catch @ 00c059d4
                       catch() { ... } // from try @ 00c05650 with catch @ 00c059d4
                       catch() { ... } // from try @ 00c056b0 with catch @ 00c059d4
                       catch() { ... } // from try @ 00c05714 with catch @ 00c059d4
                       catch() { ... } // from try @ 00c0577c with catch @ 00c059d4 */
                    /* catch() { ... } // from try @ 00c055b0 with catch @ 00c059dc */
  GetScreenRect();
  local_2a0 = -(local_1668 - local_1670);
  GetScreenRect();
  local_29c = local_1678 - local_1680;
                    /* catch() { ... } // from try @ 00c05580 with catch @ 00c05a18 */
                    /* catch() { ... } // from try @ 00c055f0 with catch @ 00c05a20 */
  local_4bb = 0;
  local_4b8 = 0;
                    /* catch() { ... } // from try @ 00c05604 with catch @ 00c05a28 */
  local_3a0 = local_29c / (float)*(int *)(local_4d0 + 0x28);
                    /* catch() { ... } // from try @ 00c05614 with catch @ 00c05a30 */
  local_e0 = 0;
  local_4a2 = 1;
  local_c0 = (float)*(int *)(local_4d0 + 0x28) * local_3a0;
  local_4c0 = 0;
  local_1ab = 1;
  local_4c8 = 0;
  local_4c4 = 0;
  local_1b4 = 0;
  local_1b0 = 0;
  local_4bc = 0;
  local_c4 = 1;
  local_39c = local_3a0;
  Background_Customizable::RenderObject::RenderObject(aRStack_8f8,(RenderObject *)&local_4d0);
  Background_Customizable::AddForegroundObject(this,aRStack_8f8);
                    /* catch() { ... } // from try @ 00c05658 with catch @ 00c05a88 */
  Background_Customizable::RenderObject::~RenderObject(aRStack_8f8);
                    /* catch() { ... } // from try @ 00c0566c with catch @ 00c05a90 */
  pSVar4 = operator_new(0x70);
                    /* catch() { ... } // from try @ 00c05680 with catch @ 00c05a98 */
  SurfaceAnim::SurfaceAnim(pSVar4);
  *(SurfaceAnim **)(this + 0x1a8) = pSVar4;
  *(undefined4 *)(pSVar4 + 0x38) = 2;
  uVar5 = GetApp();
  FUN_010edbf8(&local_1690,"game/particles2.rttex",auStack_1698);
  App::GetSmartFileName(&local_1688,uVar5,&local_1690);
                    /* catch() { ... } // from try @ 00c056b8 with catch @ 00c05ae0 */
  Surface::LoadFile((Surface *)pSVar4,&local_1688,0);
                    /* catch() { ... } // from try @ 00c056cc with catch @ 00c05ae8 */
                    /* catch() { ... } // from try @ 00c056e0 with catch @ 00c05af0 */
  if ((undefined8 *)(local_1688 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_1688 + -8);
    do {
      iVar8 = *piVar7;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar2) {
        *piVar7 = iVar8 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar8 < 1) {
      operator_delete((undefined8 *)(local_1688 + -0x18));
    }
  }
  if ((undefined8 *)(local_1690 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_1690 + -8);
    do {
      iVar8 = *piVar7;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar2) {
        *piVar7 = iVar8 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar8 < 1) {
      operator_delete((undefined8 *)(local_1690 + -0x18));
    }
  }
  GetScreenRect();
  GetScreenRect();
  Background_Customizable::RenderObject::RenderObject((RenderObject *)&local_d20);
                    /* catch() { ... } // from try @ 00c0571c with catch @ 00c05b38 */
                    /* catch() { ... } // from try @ 00c05730 with catch @ 00c05b40 */
                    /* catch() { ... } // from try @ 00c05740 with catch @ 00c05b48 */
  iVar8 = 0;
  do {
    Background_Customizable::RenderObject::RenderObject(aRStack_1148);
    Background_Customizable::RenderObject::operator=((RenderObject *)&local_d20,aRStack_1148);
    Background_Customizable::RenderObject::~RenderObject(aRStack_1148);
    local_d20 = *(undefined8 *)(this + 0x1a8);
    iVar8 = iVar8 + 1;
    local_cf2 = 1;
    local_cf3 = 1;
    local_d0c = 1;
    local_d08 = 0x41a00000;
    local_d10 = iVar8;
    local_af0 = fVar13 * -16.0;
    local_aec = fVar13 * 16.0 + (local_16b0 - local_16b8);
    local_ae8 = fVar13 * -16.0;
    local_ae4 = fVar13 * 16.0 + (local_169c - local_16a4);
    fVar10 = (float)RandomRangeFloat(5.0,10.0);
    local_cec = (float)RandomRangeFloat(25.0,50.0);
    local_cf0 = fVar13 * fVar10;
    local_cec = fVar13 * local_cec;
    local_cf4 = 1;
    local_9fb = 1;
    uVar11 = RandomRangeFloat(local_af0,local_aec);
    local_d14 = RandomRangeFloat(local_ae8,local_ae4);
    local_d18 = uVar11;
    local_a04 = uVar11;
    local_a00 = local_d14;
    local_c70 = (float)RandomRangeFloat(0.01,0.1);
    local_c70 = fVar13 * local_c70;
    local_c6c = fVar13 * 0.0;
    iVar3 = Random(2);
    if (iVar3 == 1) {
      local_cf0 = -local_cf0;
      local_c70 = -local_c70;
    }
    local_a58 = 0x10;
    local_a54 = 0x10;
    local_ad8 = 3;
    fVar10 = (float)RandomRangeFloat(0.5,1.0);
    local_bec = (float)RandomRangeFloat(0.5,1.0);
    local_bf0 = fVar13 * fVar10;
    local_bec = fVar13 * local_bec;
    local_974 = 1;
    local_9d8 = RandomRangeFloat(10.0,180.0);
    local_9eb = 1;
    Background_Customizable::RenderObject::RenderObject(aRStack_1570,(RenderObject *)&local_d20);
    Background_Customizable::AddForegroundObject(this,aRStack_1570);
    Background_Customizable::RenderObject::~RenderObject(aRStack_1570);
  } while (iVar8 < 0x100);
  lVar6 = *(long *)(this + 0x220);
  iVar8 = *(int *)(*(long *)(this + 0xa8) + 0x2c);
  fVar12 = *(float *)(lVar6 + 0x55c);
  fVar10 = *(float *)(lVar6 + 0x434);
  *(float *)(this + 0x26c) =
       *(float *)(lVar6 + 0x558) * (float)*(int *)(*(long *)(this + 0xa8) + 0x28) * 0.475 +
       *(float *)(lVar6 + 0x430);
  *(float *)(this + 0x270) = fVar12 * (float)-iVar8 * 0.775 + fVar10;
  AddVolcanicClouds((Background_Volcano *)this,fVar13);
  Background_Customizable::Init(param_1);
  Background_Customizable::RenderObject::~RenderObject((RenderObject *)&local_d20);
  Background_Customizable::RenderObject::~RenderObject((RenderObject *)&local_4d0);
  return;
}
