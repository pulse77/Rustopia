/* WARNING: Removing unreachable block (ram,0x00c0b6b8) */
/* WARNING: Removing unreachable block (ram,0x00c0b678) */
/* WARNING: Removing unreachable block (ram,0x00c0b638) */
/* WARNING: Removing unreachable block (ram,0x00c0b5f8) */
/* WARNING: Removing unreachable block (ram,0x00c0b5b8) */
/* WARNING: Removing unreachable block (ram,0x00c0b598) */
/* WARNING: Removing unreachable block (ram,0x00c0b5d8) */
/* WARNING: Removing unreachable block (ram,0x00c0b618) */
/* WARNING: Removing unreachable block (ram,0x00c0b658) */
/* WARNING: Removing unreachable block (ram,0x00c0b698) */
/* WARNING: Removing unreachable block (ram,0x00c0b6d8) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Treasure::Background_Treasure() */

void __thiscall Background_Treasure::Background_Treasure(Background_Treasure *this)

{
  SurfaceAnim *this_00;
  int iVar1;
  char cVar2;
  bool bVar3;
  long lVar4;
  undefined8 *puVar5;
  undefined8 uVar6;
  Background_Clouds *pBVar7;
  int *piVar8;
  SurfaceAnim *this_01;
  Surface *this_02;
  long lVar9;
  undefined1 auStack_e8 [8];
  long local_e0;
  long local_d8;
  undefined1 auStack_d0 [8];
  long local_c8;
  long local_c0;
  undefined1 auStack_b8 [8];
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
  Background::Background((Background *)this);
  this_01 = (SurfaceAnim *)(this + 0xa0);
  *(undefined ***)this = &PTR__Background_Treasure_01488490;
  SurfaceAnim::SurfaceAnim(this_01);
  this_00 = (SurfaceAnim *)(this + 0x130);
  SurfaceAnim::SurfaceAnim(this_00);
  *(undefined8 *)(this + 0x1a8) = 0;
  *(undefined8 *)(this + 0x1b0) = 0;
  *(undefined8 *)(this + 0x1a0) = 0;
  this[0x19] = (Background_Treasure)0x0;
  this[0x9c] = (Background_Treasure)0x0;
  puVar5 = operator_new__(0x128);
  this_02 = (Surface *)(puVar5 + 1);
  *puVar5 = 3;
  Surface::Surface(this_02);
  Surface::Surface((Surface *)(puVar5 + 0xd));
  Surface::Surface((Surface *)(puVar5 + 0x19));
  *(Surface **)(this + 0x128) = this_02;
  *(undefined4 *)(puVar5 + 8) = 2;
  *(undefined4 *)(puVar5 + 0x14) = 2;
  *(undefined4 *)(puVar5 + 0x20) = 2;
  uVar6 = GetApp();
  FUN_010edbf8(&local_70,"game/mtn_3.rttex",auStack_78);
  App::GetSmartFileName(local_68,uVar6,&local_70);
  Surface::LoadFile(this_02,local_68,0);
  if ((undefined8 *)(local_68[0] + -0x18) != &DAT_016128d0) {
                    /* catch() { ... } // from try @ 00c0b010 with catch @ 00c0b40c */
                    /* catch() { ... } // from try @ 00c0b020 with catch @ 00c0b414 */
    piVar8 = (int *)(local_68[0] + -8);
    do {
      iVar1 = *piVar8;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar3) {
        *piVar8 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_68[0] + -0x18));
    }
  }
  if ((undefined8 *)(local_70 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_70 + -8);
    do {
      iVar1 = *piVar8;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar3) {
        *piVar8 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_70 + -0x18));
    }
  }
  lVar9 = *(long *)(this + 0x128);
  uVar6 = GetApp();
  FUN_010edbf8(&local_88,"game/mtn_2.rttex",auStack_90);
  App::GetSmartFileName(&local_80,uVar6,&local_88);
  Surface::LoadFile((Surface *)(lVar9 + 0x60),&local_80,0);
  if ((undefined8 *)(local_80 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_80 + -8);
    do {
      iVar1 = *piVar8;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar3) {
        *piVar8 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
                    /* try { // try from 00c0b5ec to 00d0b633 has its CatchHandler @ 00c0b5ec
                       catch() { ... } // from try @ 00c0b5ec with catch @ 00c0b5ec
                       catch() { ... } // from try @ 00c0b840 with catch @ 00c0b5ec */
      operator_delete((undefined8 *)(local_80 + -0x18));
    }
  }
  if ((undefined8 *)(local_88 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_88 + -8);
    do {
      iVar1 = *piVar8;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar3) {
        *piVar8 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_88 + -0x18));
    }
  }
  lVar9 = *(long *)(this + 0x128);
  uVar6 = GetApp();
  FUN_010edbf8(&local_a0,"game/mtn_1.rttex",auStack_a8);
  App::GetSmartFileName(&local_98,uVar6,&local_a0);
  Surface::LoadFile((Surface *)(lVar9 + 0xc0),&local_98,0);
  if ((undefined8 *)(local_98 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_98 + -8);
    do {
      iVar1 = *piVar8;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar3) {
        *piVar8 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_98 + -0x18));
                    /* try { // try from 00c0b634 to 00d0b63b has its CatchHandler @ 00c0bacc */
    }
  }
  if ((undefined8 *)(local_a0 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_a0 + -8);
    do {
      iVar1 = *piVar8;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar3) {
        *piVar8 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
                    /* try { // try from 00c0b64c to 00d0b657 has its CatchHandler @ 00c0ba88 */
      operator_delete((undefined8 *)(local_a0 + -0x18));
    }
  }
  Surface::SetSmoothing(*(Surface **)(this + 0x128),false);
  Surface::SetSmoothing((Surface *)(*(long *)(this + 0x128) + 0x60),false);
  Surface::SetSmoothing((Surface *)(*(long *)(this + 0x128) + 0xc0),false);
  *(undefined8 *)(this + 0x28) = 0x3f8000003f800000;
  pBVar7 = operator_new(0x98);
  FUN_010edbf8(&local_b0,"game/cloud.rttex",auStack_b8);
                    /* catch() { ... } // from try @ 00c0ae7c with catch @ 00c0b2cc
                       catch() { ... } // from try @ 00c0aef0 with catch @ 00c0b2cc
                       catch() { ... } // from try @ 00c0af58 with catch @ 00c0b2cc
                       catch() { ... } // from try @ 00c0afd4 with catch @ 00c0b2cc
                       catch() { ... } // from try @ 00c0b050 with catch @ 00c0b2cc */
  Background_Clouds::Background_Clouds(pBVar7,this,&local_b0,0,0);
                    /* catch() { ... } // from try @ 00c0ae54 with catch @ 00c0b2d4 */
  *(Background_Clouds **)(this + 0x120) = pBVar7;
                    /* catch() { ... } // from try @ 00c0ae60 with catch @ 00c0b2dc */
                    /* catch() { ... } // from try @ 00c0ae6c with catch @ 00c0b2e4 */
  if ((undefined8 *)(local_b0 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_b0 + -8);
    do {
      iVar1 = *piVar8;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar3) {
        *piVar8 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
                    /* try { // try from 00c0b664 to 00d0b687 has its CatchHandler @ 00c0ba90 */
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_b0 + -0x18));
    }
  }
                    /* catch() { ... } // from try @ 00c0ae90 with catch @ 00c0b2ec */
  *(undefined4 *)(this + 0x1c) = 0x3f800000;
                    /* catch() { ... } // from try @ 00c0aea4 with catch @ 00c0b2f4 */
  *(undefined4 *)(this + 0x168) = 2;
  uVar6 = GetApp();
                    /* catch() { ... } // from try @ 00c0aeb4 with catch @ 00c0b2fc */
  FUN_010edbf8(&local_c8,"game/mtn_sky.rttex",auStack_d0);
  App::GetSmartFileName(&local_c0,uVar6,&local_c8);
  Surface::LoadFile((Surface *)this_00,&local_c0,0);
  if ((undefined8 *)(local_c0 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_c0 + -8);
    do {
      iVar1 = *piVar8;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar3) {
        *piVar8 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_c0 + -0x18));
    }
  }
  if ((undefined8 *)(local_c8 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_c8 + -8);
    do {
      iVar1 = *piVar8;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar3) {
        *piVar8 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
                    /* try { // try from 00c0b6a4 to 00d0b6b7 has its CatchHandler @ 00c0bad4 */
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_c8 + -0x18));
    }
  }
                    /* catch() { ... } // from try @ 00c0af04 with catch @ 00c0b354 */
                    /* catch() { ... } // from try @ 00c0af18 with catch @ 00c0b35c */
  Surface::SetSmoothing((Surface *)this_00,false);
                    /* catch() { ... } // from try @ 00c0af28 with catch @ 00c0b364 */
  *(undefined4 *)(this + 0xd8) = 2;
  uVar6 = GetApp();
  FUN_010edbf8(&local_e0,"game/haze.rttex",auStack_e8);
  App::GetSmartFileName(&local_d8,uVar6,&local_e0);
  Surface::LoadFile((Surface *)this_01,&local_d8,0);
                    /* catch() { ... } // from try @ 00c0af80 with catch @ 00c0b3ac */
  if ((undefined8 *)(local_d8 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_d8 + -8);
    do {
      iVar1 = *piVar8;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar3) {
        *piVar8 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
                    /* try { // try from 00c0b6c8 to 00d0b6d7 has its CatchHandler @ 00c0bae4 */
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_d8 + -0x18));
    }
  }
                    /* catch() { ... } // from try @ 00c0af94 with catch @ 00c0b3b4 */
                    /* catch() { ... } // from try @ 00c0afa4 with catch @ 00c0b3bc */
  if ((undefined8 *)(local_e0 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_e0 + -8);
    do {
      iVar1 = *piVar8;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar3) {
        *piVar8 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_e0 + -0x18));
    }
  }
  SurfaceAnim::SetupAnim(this_01,1,1);
  *(undefined4 *)(this + 0x118) = 0x3f800000;
  *(undefined8 *)(this + 0x110) = 0x3f8000003f800000;
  if (lVar4 != local_58) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
                    /* catch() { ... } // from try @ 00c0affc with catch @ 00c0b404 */
  return;
}
