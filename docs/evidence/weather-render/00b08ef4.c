
/* WARNING: Removing unreachable block (ram,0x00b09358) */
/* WARNING: Removing unreachable block (ram,0x00b09318) */
/* WARNING: Removing unreachable block (ram,0x00b092d8) */
/* WARNING: Removing unreachable block (ram,0x00b09298) */
/* WARNING: Removing unreachable block (ram,0x00b092b8) */
/* WARNING: Removing unreachable block (ram,0x00b092f8) */
/* WARNING: Removing unreachable block (ram,0x00b09338) */
/* WARNING: Removing unreachable block (ram,0x00b09378) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Growch::Growch(Background*) */

void __thiscall Growch::Growch(Growch *this,Background *param_1)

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
                    /* try { // try from 00b08f04 to 00c08f13 has its CatchHandler @ 00b0942c */
  local_58 = ___stack_chk_guard;
  Surface::Surface((Surface *)this);
  this_00 = (SurfaceAnim *)(this + 0x60);
                    /* try { // try from 00b08f30 to 00c08f43 has its CatchHandler @ 00b09464 */
  SurfaceAnim::SurfaceAnim(this_00);
  this_01 = (SurfaceAnim *)(this + 0xd0);
  SurfaceAnim::SurfaceAnim(this_01);
                    /* try { // try from 00b08f44 to 00c08f4f has its CatchHandler @ 00b0946c */
  this_02 = (SurfaceAnim *)(this + 0x140);
  SurfaceAnim::SurfaceAnim(this_02);
                    /* try { // try from 00b08f50 to 00c08feb has its CatchHandler @ 00b08e80 */
  *(Background **)(this + 0x1b0) = param_1;
  *(undefined4 *)(this + 0x38) = 0;
  Surface::SetSmoothing((Surface *)this,true);
  uVar5 = GetApp();
  FUN_010edbf8(&local_70,"game/groch_b.rttex",auStack_78);
  App::GetSmartFileName(local_68,uVar5,&local_70);
  Surface::LoadFile((Surface *)this,local_68,0);
  if ((undefined8 *)(local_68[0] + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_68[0] + -8);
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
                    /* try { // try from 00b08fec to 00c08fff has its CatchHandler @ 00b094a4 */
  FUN_010edbf8(&local_88,"game/groch_h.rttex",auStack_90);
                    /* try { // try from 00b09000 to 00c0901b has its CatchHandler @ 00b094ac */
  App::GetSmartFileName(&local_80,uVar5,&local_88);
  Surface::LoadFile((Surface *)this_02,&local_80,0);
                    /* try { // try from 00b0901c to 00c09037 has its CatchHandler @ 00b08e80 */
  if ((undefined8 *)(local_80 + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_80 + -8);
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
                    /* try { // try from 00b09038 to 00c0904b has its CatchHandler @ 00b094e4 */
  SurfaceAnim::SetupAnim(this_02,2,1);
  *(undefined4 *)(this + 0x98) = 0;
                    /* try { // try from 00b0904c to 00c0905b has its CatchHandler @ 00b094ec */
  Surface::SetSmoothing((Surface *)this_00,true);
  uVar5 = GetApp();
                    /* try { // try from 00b0905c to 00c09087 has its CatchHandler @ 00b08e80 */
  FUN_010edbf8(&local_a0,"game/groch_l.rttex",auStack_a8);
  App::GetSmartFileName(&local_98,uVar5,&local_a0);
                    /* try { // try from 00b09088 to 00c0909b has its CatchHandler @ 00b09524 */
  Surface::LoadFile((Surface *)this_00,&local_98,0);
                    /* try { // try from 00b0909c to 00c090a7 has its CatchHandler @ 00b0952c */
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
      operator_delete((undefined8 *)(local_a0 + -0x18));
    }
  }
                    /* try { // try from 00b090b8 to 00c090cb has its CatchHandler @ 00b09564 */
  SurfaceAnim::SetupAnim(this_00,2,1);
  *(undefined4 *)(this + 0x108) = 0;
                    /* try { // try from 00b090cc to 00c090db has its CatchHandler @ 00b0956c */
  Surface::SetSmoothing((Surface *)this_01,true);
  uVar5 = GetApp();
                    /* try { // try from 00b090dc to 00c0910f has its CatchHandler @ 00b08e80 */
  FUN_010edbf8(&local_b8,"game/groch_a.rttex",auStack_c0);
  App::GetSmartFileName(&local_b0,uVar5,&local_b8);
  Surface::LoadFile((Surface *)this_01,&local_b0,0);
                    /* try { // try from 00b09110 to 00c09123 has its CatchHandler @ 00b095b8 */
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
    }
  }
                    /* try { // try from 00b09124 to 00c09143 has its CatchHandler @ 00b093a0 */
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
      operator_delete((undefined8 *)(local_b8 + -0x18));
    }
  }
  SurfaceAnim::SetupAnim(this_01,4,1);
                    /* try { // try from 00b09144 to 00c095cf has its CatchHandler @ 00b08e80 */
  *(undefined8 *)(this + 0x1c8) = 0xc100000000000000;
  *(undefined8 *)(this + 0x1c0) = 0x4270000000000000;
  *(undefined8 *)(this + 0x1d8) = 0x40c0000000000000;
  *(undefined8 *)(this + 0x1d0) = 0x41a00000c1a00000;
  if (lVar4 != local_58) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
  return;
}

