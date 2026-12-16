
/* WARNING: Removing unreachable block (ram,0x00b0b28c) */
/* WARNING: Removing unreachable block (ram,0x00b0b24c) */
/* WARNING: Removing unreachable block (ram,0x00b0b20c) */
/* WARNING: Removing unreachable block (ram,0x00b0b1cc) */
/* WARNING: Removing unreachable block (ram,0x00b0b1ec) */
/* WARNING: Removing unreachable block (ram,0x00b0b22c) */
/* WARNING: Removing unreachable block (ram,0x00b0b26c) */
/* WARNING: Removing unreachable block (ram,0x00b0b2ac) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Growch2::Growch2(Background*) */

void __thiscall Growch2::Growch2(Growch2 *this,Background *param_1)

{
  SurfaceAnim *this_00;
  SurfaceAnim *this_01;
  SurfaceAnim *this_02;
  int iVar1;
  char cVar2;
  bool bVar3;
  long lVar4;
  undefined8 uVar5;
  int *piVar6;
  undefined1 auStack_c0 [8];
  long local_b8;
  long local_b0;
  undefined1 auStack_a8 [8];
  long local_a0;
  long local_98;
  undefined1 auStack_90 [8];
  long local_88;
  long local_80;
  undefined1 auStack_78 [8];
  long local_70;
  long local_68 [2];
  long local_58;
  
  lVar4 = ___stack_chk_guard;
  local_58 = ___stack_chk_guard;
  Surface::Surface((Surface *)this);
  this_00 = (SurfaceAnim *)(this + 0x60);
  SurfaceAnim::SurfaceAnim(this_00);
  this_01 = (SurfaceAnim *)(this + 0xd0);
  SurfaceAnim::SurfaceAnim(this_01);
  this_02 = (SurfaceAnim *)(this + 0x140);
  SurfaceAnim::SurfaceAnim(this_02);
  *(Background **)(this + 0x1b0) = param_1;
  *(undefined4 *)(this + 0x38) = 0;
  Surface::SetSmoothing((Surface *)this,true);
  uVar5 = GetApp();
  FUN_010edbf8(&local_70,"game/groch_b.rttex",auStack_78);
  App::GetSmartFileName(local_68,uVar5,&local_70);
  Surface::LoadFile((Surface *)this,local_68,0);
                    /* catch() { ... } // from try @ 00b0ac20 with catch @ 00b0aec8
                       catch() { ... } // from try @ 00b0adb0 with catch @ 00b0aec8 */
                    /* catch() { ... } // from try @ 00b0acc4 with catch @ 00b0aecc */
                    /* catch() { ... } // from try @ 00b0acd8 with catch @ 00b0aed0 */
  if ((undefined8 *)(local_68[0] + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_68[0] + -8);
    do {
                    /* try { // try from 00b0b0bc to 00c0b0f3 has its CatchHandler @ 00b0af78 */
      iVar1 = *piVar6;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar6,0x10);
      if (bVar3) {
        *piVar6 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_68[0] + -0x18));
    }
  }
  if ((undefined8 *)(local_70 + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_70 + -8);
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
      operator_delete((undefined8 *)(local_70 + -0x18));
    }
  }
  *(undefined4 *)(this + 0x178) = 0;
  Surface::SetSmoothing((Surface *)this_02,true);
  uVar5 = GetApp();
                    /* catch() { ... } // from try @ 00b0acfc with catch @ 00b0af0c */
                    /* catch() { ... } // from try @ 00b0ad10 with catch @ 00b0af10 */
  FUN_010edbf8(&local_88,"game/groch_h.rttex",auStack_90);
  App::GetSmartFileName(&local_80,uVar5,&local_88);
  Surface::LoadFile((Surface *)this_02,&local_80,0);
  if ((undefined8 *)(local_80 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 00b0b0f4 to 00c0b107 has its CatchHandler @ 00b0ba78 */
    piVar6 = (int *)(local_80 + -8);
    do {
      iVar1 = *piVar6;
                    /* try { // try from 00b0b108 to 00c0b113 has its CatchHandler @ 00b0ba7c */
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar6,0x10);
      if (bVar3) {
        *piVar6 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_80 + -0x18));
    }
  }
  if ((undefined8 *)(local_88 + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_88 + -8);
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
      operator_delete((undefined8 *)(local_88 + -0x18));
    }
  }
  SurfaceAnim::SetupAnim(this_02,2,1);
  *(undefined4 *)(this + 0x98) = 0;
  Surface::SetSmoothing((Surface *)this_00,true);
                    /* catch() { ... } // from try @ 00b0afe4 with catch @ 00b0af78
                       catch() { ... } // from try @ 00b0b030 with catch @ 00b0af78
                       catch() { ... } // from try @ 00b0b0bc with catch @ 00b0af78
                       catch() { ... } // from try @ 00b0b114 with catch @ 00b0af78
                       catch() { ... } // from try @ 00b0b38c with catch @ 00b0af78
                       catch() { ... } // from try @ 00b0b3f4 with catch @ 00b0af78
                       catch() { ... } // from try @ 00b0b4fc with catch @ 00b0af78
                       catch() { ... } // from try @ 00b0b5dc with catch @ 00b0af78 */
  uVar5 = GetApp();
  FUN_010edbf8(&local_a0,"game/groch_l.rttex",auStack_a8);
  App::GetSmartFileName(&local_98,uVar5,&local_a0);
  Surface::LoadFile((Surface *)this_00,&local_98,0);
                    /* try { // try from 00b0afc0 to 00c0afd3 has its CatchHandler @ 00b0b95c */
  if ((undefined8 *)(local_98 + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_98 + -8);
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
                    /* try { // try from 00b0b264 to 00c0b26f has its CatchHandler @ 00b0bab8 */
      operator_delete((undefined8 *)(local_98 + -0x18));
    }
  }
  if ((undefined8 *)(local_a0 + -0x18) != &DAT_016128d0) {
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
                    /* try { // try from 00b0b280 to 00c0b293 has its CatchHandler @ 00b0baf0 */
      operator_delete((undefined8 *)(local_a0 + -0x18));
    }
  }
                    /* try { // try from 00b0afd4 to 00c0afe3 has its CatchHandler @ 00b0b960 */
  SurfaceAnim::SetupAnim(this_00,2,1);
                    /* try { // try from 00b0afe4 to 00c0b00b has its CatchHandler @ 00b0af78 */
  *(undefined4 *)(this + 0x108) = 0;
  Surface::SetSmoothing((Surface *)this_01,true);
  uVar5 = GetApp();
                    /* try { // try from 00b0b00c to 00c0b01f has its CatchHandler @ 00b0b9f0 */
  FUN_010edbf8(&local_b8,"game/groch_a.rttex",auStack_c0);
  App::GetSmartFileName(&local_b0,uVar5,&local_b8);
                    /* try { // try from 00b0b020 to 00c0b02f has its CatchHandler @ 00b0b9f4 */
  Surface::LoadFile((Surface *)this_01,&local_b0,0);
                    /* try { // try from 00b0b030 to 00c0b083 has its CatchHandler @ 00b0af78 */
  if ((undefined8 *)(local_b0 + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_b0 + -8);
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
      operator_delete((undefined8 *)(local_b0 + -0x18));
                    /* try { // try from 00b0b2a8 to 00c0b2bb has its CatchHandler @ 00b0bafc */
    }
  }
  if ((undefined8 *)(local_b8 + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_b8 + -8);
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
                    /* try { // try from 00b0b2c0 to 00c0b2cb has its CatchHandler @ 00b0bb04 */
      operator_delete((undefined8 *)(local_b8 + -0x18));
    }
  }
  SurfaceAnim::SetupAnim(this_01,4,1);
  *(undefined8 *)(this + 0x1cc) = 0xc100000000000000;
  *(undefined8 *)(this + 0x1c4) = 0x4270000000000000;
  *(undefined8 *)(this + 0x1dc) = 0x40c0000000000000;
  *(undefined8 *)(this + 0x1d4) = 0x41a00000c1a00000;
  *(undefined4 *)(this + 0x1b8) = 0;
                    /* try { // try from 00b0b084 to 00c0b097 has its CatchHandler @ 00b0ba64 */
  if (lVar4 != local_58) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
                    /* try { // try from 00b0b09c to 00c0b0bb has its CatchHandler @ 00b0b9a4 */
  return;
}

