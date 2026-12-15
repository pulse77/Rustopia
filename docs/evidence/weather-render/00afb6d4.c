/* WARNING: Removing unreachable block (ram,0x00afbd4c) */
/* WARNING: Removing unreachable block (ram,0x00afbd0c) */
/* WARNING: Removing unreachable block (ram,0x00afbccc) */
/* WARNING: Removing unreachable block (ram,0x00afbc8c) */
/* WARNING: Removing unreachable block (ram,0x00afbc4c) */
/* WARNING: Removing unreachable block (ram,0x00afbc0c) */
/* WARNING: Removing unreachable block (ram,0x00afbc2c) */
/* WARNING: Removing unreachable block (ram,0x00afbc6c) */
/* WARNING: Removing unreachable block (ram,0x00afbcac) */
/* WARNING: Removing unreachable block (ram,0x00afbcec) */
/* WARNING: Removing unreachable block (ram,0x00afbd2c) */
/* WARNING: Removing unreachable block (ram,0x00afbd6c) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Night::Background_Night(int) */

void __thiscall Background_Night::Background_Night(Background_Night *this,int param_1)

{
  SurfaceAnim *this_00;
  SurfaceAnim *this_01;
  int iVar1;
  char cVar2;
  bool bVar3;
  long lVar4;
  undefined8 uVar5;
  undefined8 *puVar6;
  int *piVar7;
  Surface *pSVar8;
  long lVar9;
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
                    /* try { // try from 00afb6d8 to 00bfb6eb has its CatchHandler @ 00afe868 */
                    /* try { // try from 00afb6ec to 00bfb6ff has its CatchHandler @ 00afe878 */
                    /* try { // try from 00afb704 to 00bfb70b has its CatchHandler @ 00afe8c8 */
  local_68 = ___stack_chk_guard;
                    /* try { // try from 00afb70c to 00bfb71f has its CatchHandler @ 00afe8d0 */
  Background::Background((Background *)this);
  this_00 = (SurfaceAnim *)(this + 0xb0);
  *(undefined8 *)(this + 0xa8) = 0;
                    /* try { // try from 00afb720 to 00bfb793 has its CatchHandler @ 00afdad8 */
  *(undefined ***)this = &PTR__Background_Night_0147e940;
  SurfaceAnim::SurfaceAnim(this_00);
  this_01 = (SurfaceAnim *)(this + 0x120);
  SurfaceAnim::SurfaceAnim(this_01);
  pSVar8 = (Surface *)(this + 0x198);
  Surface::Surface(pSVar8);
  *(undefined8 *)(this + 0x208) = 0;
  *(undefined8 *)(this + 0x200) = 0;
  *(undefined8 *)(this + 0x1f8) = 0;
  *(int *)(this + 0x9c) = param_1;
  this[0x19] = (Background_Night)0x0;
  *(undefined4 *)(this + 0x1d0) = 0;
  Surface::SetSmoothing(pSVar8,true);
  uVar5 = GetApp();
  FUN_010edbf8(&local_80,"game/night_back.rttex",auStack_88);
  App::GetSmartFileName(local_78,uVar5,&local_80);
  Surface::LoadFile(pSVar8,local_78,0);
  if ((undefined8 *)(local_78[0] + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_78[0] + -8);
    do {
      iVar1 = *piVar7;
                    /* try { // try from 00afba70 to 00bfba9f has its CatchHandler @ 00afea60 */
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
                    /* try { // try from 00afb7c4 to 00bfb7d7 has its CatchHandler @ 00afe920 */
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
                    /* try { // try from 00afbc48 to 00bfbc53 has its CatchHandler @ 00afebcc */
    }
  }
  *(undefined4 *)(this + 0xe8) = 2;
  uVar5 = GetApp();
                    /* try { // try from 00afb7dc to 00bfb7f7 has its CatchHandler @ 00afe1a8 */
  FUN_010edbf8(&local_98,"game/moon.rttex",auStack_a0);
                    /* try { // try from 00afb7f8 to 00bfb80b has its CatchHandler @ 00afe9bc */
  App::GetSmartFileName(&local_90,uVar5,&local_98);
  Surface::LoadFile((Surface *)this_00,&local_90,0);
  if ((undefined8 *)(local_90 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_90 + -8);
                    /* try { // try from 00afbab0 to 00bfbb17 has its CatchHandler @ 00afd64c */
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
                    /* try { // try from 00afbc80 to 00bfbcaf has its CatchHandler @ 00afea64 */
      operator_delete((undefined8 *)(local_98 + -0x18));
    }
  }
                    /* try { // try from 00afb834 to 00bfb83f has its CatchHandler @ 00afed4c */
  SurfaceAnim::SetupAnim(this_00,1,1);
  *(undefined4 *)(this + 0x158) = 2;
  uVar5 = GetApp();
  FUN_010edbf8(&local_b0,"game/stars.rttex",auStack_b8);
                    /* try { // try from 00afb86c to 00bfb89b has its CatchHandler @ 00afebb4 */
  App::GetSmartFileName(&local_a8,uVar5,&local_b0);
  Surface::LoadFile((Surface *)this_01,&local_a8,0);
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
                    /* try { // try from 00afbb18 to 00bfbb2b has its CatchHandler @ 00afe2cc */
    piVar7 = (int *)(local_b0 + -8);
    do {
      iVar1 = *piVar7;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar3) {
        *piVar7 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
                    /* try { // try from 00afbb2c to 00bfbb37 has its CatchHandler @ 00afe2d4 */
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_b0 + -0x18));
                    /* try { // try from 00afbcc8 to 00bfbccf has its CatchHandler @ 00afd64c */
    }
  }
                    /* try { // try from 00afb8ac to 00bfb8bf has its CatchHandler @ 00afd64c */
  SurfaceAnim::SetupAnim(this_01,4,4);
  puVar6 = operator_new__(0x128);
  pSVar8 = (Surface *)(puVar6 + 1);
  *puVar6 = 3;
  Surface::Surface(pSVar8);
                    /* try { // try from 00afb8dc to 00bfb8ef has its CatchHandler @ 00afe160 */
  Surface::Surface((Surface *)(puVar6 + 0xd));
                    /* try { // try from 00afb8f0 to 00bfb903 has its CatchHandler @ 00afe1a0 */
  Surface::Surface((Surface *)(puVar6 + 0x19));
  *(Surface **)(this + 400) = pSVar8;
  *(undefined4 *)(puVar6 + 8) = 2;
  *(undefined4 *)(puVar6 + 0x14) = 2;
  *(undefined4 *)(puVar6 + 0x20) = 2;
                    /* try { // try from 00afb908 to 00bfb90f has its CatchHandler @ 00afe1e0 */
  uVar5 = GetApp();
                    /* try { // try from 00afb910 to 00bfb923 has its CatchHandler @ 00afe1e8 */
  FUN_010edbf8(&local_c8,"game/hills3.rttex",auStack_d0);
                    /* try { // try from 00afb924 to 00bfb997 has its CatchHandler @ 00afd740 */
  App::GetSmartFileName(&local_c0,uVar5,&local_c8);
  Surface::LoadFile(pSVar8,&local_c0,0);
  if ((undefined8 *)(local_c0 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 00afbb3c to 00bfbb4f has its CatchHandler @ 00afe2dc */
    piVar7 = (int *)(local_c0 + -8);
    do {
      iVar1 = *piVar7;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar3) {
        *piVar7 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
                    /* try { // try from 00afbb50 to 00bfbb6f has its CatchHandler @ 00afe2e4 */
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
                    /* try { // try from 00afbce4 to 00bfbd27 has its CatchHandler @ 00afd988 */
      operator_delete((undefined8 *)(local_c0 + -0x18));
    }
  }
  if ((undefined8 *)(local_c8 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_c8 + -8);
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
      operator_delete((undefined8 *)(local_c8 + -0x18));
    }
  }
  lVar9 = *(long *)(this + 400);
  uVar5 = GetApp();
  FUN_010edbf8(&local_e0,"game/hills2.rttex",auStack_e8);
  App::GetSmartFileName(&local_d8,uVar5,&local_e0);
  Surface::LoadFile((Surface *)(lVar9 + 0x60),&local_d8,0);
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
                    /* try { // try from 00afbb98 to 00bfbbd3 has its CatchHandler @ 00afd64c */
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_d8 + -0x18));
    }
  }
  if ((undefined8 *)(local_e0 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_e0 + -8);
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
      operator_delete((undefined8 *)(local_e0 + -0x18));
    }
  }
  lVar9 = *(long *)(this + 400);
                    /* try { // try from 00afb9c8 to 00bfb9db has its CatchHandler @ 00afe230 */
  uVar5 = GetApp();
                    /* try { // try from 00afb9e0 to 00bfb9fb has its CatchHandler @ 00afd7c8 */
  FUN_010edbf8(&local_f8,"game/hills1.rttex",auStack_100);
  App::GetSmartFileName(&local_f0,uVar5,&local_f8);
                    /* try { // try from 00afb9fc to 00bfba0f has its CatchHandler @ 00afe238 */
  Surface::LoadFile((Surface *)(lVar9 + 0xc0),&local_f0,0);
  if ((undefined8 *)(local_f0 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_f0 + -8);
    do {
                    /* try { // try from 00afbbd4 to 00bfbbe7 has its CatchHandler @ 00afe32c */
      iVar1 = *piVar7;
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
                    /* try { // try from 00afbbec to 00bfbc0b has its CatchHandler @ 00afd800 */
    piVar7 = (int *)(local_f8 + -8);
    do {
      iVar1 = *piVar7;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar3) {
        *piVar7 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
                    /* try { // try from 00afbd78 to 00bfbd8b has its CatchHandler @ 00afe3e0 */
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_f8 + -0x18));
    }
  }
  *(undefined4 *)(this + 0x28) = 0x3f800000;
  *(undefined4 *)(this + 0x2c) = 0x3f800000;
  *(undefined4 *)(this + 0x1c) = 0x3f800000;
                    /* try { // try from 00afba38 to 00bfba43 has its CatchHandler @ 00afebc8 */
  if (lVar4 != local_68) {
                    /* WARNING: Subroutine does not return */
                    /* try { // try from 00afc04c to 00bfc05f has its CatchHandler @ 00afe534 */
    __stack_chk_fail();
  }
  return;
}
