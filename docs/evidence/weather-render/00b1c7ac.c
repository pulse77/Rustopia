/* WARNING: Removing unreachable block (ram,0x00b1d708) */
/* WARNING: Removing unreachable block (ram,0x00b1d690) */
/* WARNING: Removing unreachable block (ram,0x00b1d004) */
/* WARNING: Removing unreachable block (ram,0x00b1d2e0) */
/* WARNING: Removing unreachable block (ram,0x00b1d2a0) */
/* WARNING: Removing unreachable block (ram,0x00b1d260) */
/* WARNING: Removing unreachable block (ram,0x00b1d220) */
/* WARNING: Removing unreachable block (ram,0x00b1d240) */
/* WARNING: Removing unreachable block (ram,0x00b1d280) */
/* WARNING: Removing unreachable block (ram,0x00b1d2c0) */
/* WARNING: Removing unreachable block (ram,0x00b1d300) */
/* WARNING: Removing unreachable block (ram,0x00b1d024) */
/* WARNING: Removing unreachable block (ram,0x00b1d6b0) */
/* WARNING: Removing unreachable block (ram,0x00b1d728) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Jungle::Background_Jungle() */

void __thiscall Background_Jungle::Background_Jungle(Background_Jungle *this)

{
  undefined4 uVar1;
  char cVar2;
  float fVar3;
  bool bVar4;
  undefined4 uVar5;
  int iVar6;
  Surface *pSVar7;
  undefined8 uVar8;
  undefined8 *puVar9;
  Background_Jungle *pBVar10;
  int *piVar11;
  Background_Jungle *pBVar12;
  long lVar13;
  long lVar14;
  Background_Jungle *pBVar15;
  Background_Jungle *pBVar16;
  Background_Jungle *pBVar17;
  SurfaceAnim *pSVar18;
  long lVar19;
  float fVar20;
  undefined4 uVar21;
  float fVar22;
  float fVar23;
  long local_188;
  long local_180;
  undefined1 auStack_178 [8];
  long local_170;
  long local_168;
  long local_160;
  long local_158;
  float local_150;
  float local_148;
  float local_140;
  float local_138;
  float local_12c;
  float local_124;
  long local_120;
  long local_118;
  undefined1 auStack_110 [8];
  long local_108;
  long local_100;
  undefined1 auStack_f8 [8];
  long local_f0;
  long local_e8;
  undefined1 auStack_e0 [8];
  undefined1 auStack_d8 [8];
  undefined1 auStack_d0 [8];
  undefined1 auStack_c8 [8];
  undefined1 auStack_c0 [8];
  undefined1 auStack_b8 [16];
  long local_a8;

  local_a8 = ___stack_chk_guard;
  Background::Background((Background *)this);
  *(undefined ***)this = &PTR__Background_Jungle_0147f220;
  FUN_010edbf8(this + 0xd0,"game/jungle_hills.rttex",auStack_b8);
  FUN_010edbf8(this + 0xd8,"game/jungle_hills2.rttex",auStack_c0);
                    /* catch() { ... } // from try @ 00b1ad24 with catch @ 00b1c844 */
  FUN_010edbf8(this + 0xe0,"game/jungle_zigarat.rttex",auStack_c8);
                    /* catch() { ... } // from try @ 00b1ada4 with catch @ 00b1c84c */
  FUN_010edbf8(this + 0xe8,"game/jungle_tree.rttex",auStack_d0);
  FUN_010edbf8(this + 0xf0,"game/jungle_tree02.rttex",auStack_d8);
                    /* catch() { ... } // from try @ 00b1ade0 with catch @ 00b1c884 */
  *(undefined8 *)(this + 0x470) = 0;
  *(undefined8 *)(this + 0x468) = 0;
  *(undefined8 *)(this + 0x460) = 0;
  *(undefined8 *)(this + 0x458) = 0;
  *(undefined8 *)(this + 0x490) = 0;
  *(undefined8 *)(this + 0x488) = 0;
  *(undefined8 *)(this + 0x480) = 0;
  *(undefined8 *)(this + 0x478) = 0;
  *(undefined8 *)(this + 0x4b0) = 0;
  *(undefined8 *)(this + 0x4a8) = 0;
  *(undefined8 *)(this + 0x4a0) = 0;
  *(undefined8 *)(this + 0x498) = 0;
  *(undefined8 *)(this + 0x4d0) = 0;
  *(undefined8 *)(this + 0x4c8) = 0;
                    /* catch() { ... } // from try @ 00b1bc84 with catch @ 00b1c8bc */
  *(undefined8 *)(this + 0x4c0) = 0;
  *(undefined8 *)(this + 0x4b8) = 0;
                    /* catch() { ... } // from try @ 00b1bcb0 with catch @ 00b1c8c4 */
  *(undefined8 *)(this + 0x4f0) = 0;
  *(undefined8 *)(this + 0x4e8) = 0;
                    /* catch() { ... } // from try @ 00b1ace4 with catch @ 00b1c8cc */
  *(undefined8 *)(this + 0x4e0) = 0;
  *(undefined8 *)(this + 0x4d8) = 0;
                    /* catch() { ... } // from try @ 00b1ad00 with catch @ 00b1c8d4 */
  *(undefined8 *)(this + 0x510) = 0;
  *(undefined8 *)(this + 0x508) = 0;
                    /* catch() { ... } // from try @ 00b1ad0c with catch @ 00b1c8dc */
  *(undefined8 *)(this + 0x500) = 0;
  *(undefined8 *)(this + 0x4f8) = 0;
                    /* catch() { ... } // from try @ 00b1ad44 with catch @ 00b1c8e4 */
  *(undefined8 *)(this + 0x530) = 0;
  *(undefined8 *)(this + 0x528) = 0;
  *(undefined8 *)(this + 0x520) = 0;
  *(undefined8 *)(this + 0x518) = 0;
  *(undefined8 *)(this + 0x550) = 0;
  *(undefined8 *)(this + 0x548) = 0;
  *(undefined8 *)(this + 0x540) = 0;
  *(undefined8 *)(this + 0x538) = 0;
  *(undefined8 *)(this + 0x570) = 0;
  *(undefined8 *)(this + 0x568) = 0;
  *(undefined8 *)(this + 0x560) = 0;
  *(undefined8 *)(this + 0x558) = 0;
  *(undefined8 *)(this + 0x590) = 0;
  *(undefined8 *)(this + 0x588) = 0;
  *(undefined8 *)(this + 0x580) = 0;
  *(undefined8 *)(this + 0x578) = 0;
  *(undefined8 *)(this + 0x5b0) = 0;
  *(undefined8 *)(this + 0x5a8) = 0;
  *(undefined8 *)(this + 0x5a0) = 0;
  *(undefined8 *)(this + 0x598) = 0;
  *(undefined8 *)(this + 0x5d0) = 0;
  *(undefined8 *)(this + 0x5c8) = 0;
                    /* catch() { ... } // from try @ 00b1ad90 with catch @ 00b1c93c */
  *(undefined8 *)(this + 0x5c0) = 0;
  *(undefined8 *)(this + 0x5b8) = 0;
                    /* catch() { ... } // from try @ 00b1adcc with catch @ 00b1c944 */
  *(undefined8 *)(this + 0x5f0) = 0;
  *(undefined8 *)(this + 0x5e8) = 0;
                    /* catch() { ... } // from try @ 00b1bc9c with catch @ 00b1c94c */
  *(undefined8 *)(this + 0x5e0) = 0;
  *(undefined8 *)(this + 0x5d8) = 0;
                    /* catch() { ... } // from try @ 00b1bd1c with catch @ 00b1c954 */
  *(undefined8 *)(this + 0x610) = 0;
  *(undefined8 *)(this + 0x608) = 0;
                    /* catch() { ... } // from try @ 00b1bd28 with catch @ 00b1c95c */
  *(undefined8 *)(this + 0x600) = 0;
  *(undefined8 *)(this + 0x5f8) = 0;
  *(undefined8 *)(this + 0x630) = 0;
  *(undefined8 *)(this + 0x628) = 0;
  *(undefined8 *)(this + 0x620) = 0;
  *(undefined8 *)(this + 0x618) = 0;
  *(undefined8 *)(this + 0x650) = 0;
  *(undefined8 *)(this + 0x648) = 0;
  *(undefined8 *)(this + 0x640) = 0;
  *(undefined8 *)(this + 0x638) = 0;
                    /* catch() { ... } // from try @ 00b1bce8 with catch @ 00b1c984 */
  *(undefined8 *)(this + 0x670) = 0;
  *(undefined8 *)(this + 0x668) = 0;
  *(undefined8 *)(this + 0x660) = 0;
  *(undefined8 *)(this + 0x658) = 0;
  *(undefined8 *)(this + 0x690) = 0;
  *(undefined8 *)(this + 0x688) = 0;
  *(undefined8 *)(this + 0x680) = 0;
  *(undefined8 *)(this + 0x678) = 0;
  *(undefined8 *)(this + 0x6b0) = 0;
  *(undefined8 *)(this + 0x6a8) = 0;
  *(undefined8 *)(this + 0x6a0) = 0;
  *(undefined8 *)(this + 0x698) = 0;
  *(undefined8 *)(this + 0x6d0) = 0;
  *(undefined8 *)(this + 0x6c8) = 0;
  *(undefined8 *)(this + 0x6c0) = 0;
  *(undefined8 *)(this + 0x6b8) = 0;
  *(undefined8 *)(this + 0x6f0) = 0;
  *(undefined8 *)(this + 0x6e8) = 0;
  *(undefined8 *)(this + 0x6e0) = 0;
  *(undefined8 *)(this + 0x6d8) = 0;
  *(undefined8 *)(this + 0x710) = 0;
  *(undefined8 *)(this + 0x708) = 0;
  *(undefined8 *)(this + 0x700) = 0;
  *(undefined8 *)(this + 0x6f8) = 0;
  *(undefined8 *)(this + 0x730) = 0;
  *(undefined8 *)(this + 0x728) = 0;
  *(undefined8 *)(this + 0x720) = 0;
  *(undefined8 *)(this + 0x718) = 0;
  *(undefined8 *)(this + 0x750) = 0;
  *(undefined8 *)(this + 0x748) = 0;
  *(undefined8 *)(this + 0x740) = 0;
  *(undefined8 *)(this + 0x738) = 0;
  FUN_010edbf8(this + 0x8d8,"game/jungle_fern.rttex",auStack_e0);
  lVar19 = -0x800;
  do {
    lVar13 = lVar19 + 0x40;
    *(undefined8 *)(this + lVar19 + 0x19f8) = 0;
    *(undefined8 *)(this + lVar19 + 0x19f0) = 0;
    *(undefined8 *)(this + lVar19 + 0x19e8) = 0;
    *(undefined8 *)(this + lVar19 + 0x19e0) = 0;
    *(undefined8 *)(this + lVar19 + 0x1a18) = 0;
    *(undefined8 *)(this + lVar19 + 0x1a10) = 0;
    *(undefined8 *)(this + lVar19 + 0x1a08) = 0;
    *(undefined8 *)(this + lVar19 + 0x1a00) = 0;
    lVar19 = lVar13;
  } while (lVar13 != 0);
  *(undefined4 *)(this + 0x1dec) = 0;
  *(undefined4 *)(this + 0x1df0) = 0;
  this[0x19] = (Background_Jungle)0x0;
  pSVar7 = operator_new(0x60);
  Surface::Surface(pSVar7);
  *(Surface **)(this + 0xa0) = pSVar7;
  *(undefined4 *)(pSVar7 + 0x38) = 2;
  uVar8 = GetApp();
  FUN_010edbf8(&local_f0,"game/jungle_sky.rttex",auStack_f8);
  App::GetSmartFileName(&local_e8,uVar8,&local_f0);
  Surface::LoadFile(pSVar7,&local_e8,0);
  if ((undefined8 *)(local_e8 + -0x18) != &DAT_016128d0) {
    piVar11 = (int *)(local_e8 + -8);
    do {
      iVar6 = *piVar11;
      cVar2 = '\x01';
      bVar4 = (bool)ExclusiveMonitorPass(piVar11,0x10);
      if (bVar4) {
        *piVar11 = iVar6 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
                    /* try { // try from 00b1d230 to 00c1d23b has its CatchHandler @ 00b1d354 */
    if (iVar6 < 1) {
      operator_delete((undefined8 *)(local_e8 + -0x18));
    }
  }
  if ((undefined8 *)(local_f0 + -0x18) != &DAT_016128d0) {
    piVar11 = (int *)(local_f0 + -8);
    do {
      iVar6 = *piVar11;
      cVar2 = '\x01';
      bVar4 = (bool)ExclusiveMonitorPass(piVar11,0x10);
      if (bVar4) {
        *piVar11 = iVar6 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar6 < 1) {
      operator_delete((undefined8 *)(local_f0 + -0x18));
    }
  }
  pSVar7 = operator_new(0x60);
  Surface::Surface(pSVar7);
  *(Surface **)(this + 200) = pSVar7;
  *(undefined4 *)(pSVar7 + 0x38) = 2;
  uVar8 = GetApp();
  FUN_010edbf8(&local_108,"game/haze.rttex",auStack_110);
  App::GetSmartFileName(&local_100,uVar8,&local_108);
  Surface::LoadFile(pSVar7,&local_100,0);
  if ((undefined8 *)(local_100 + -0x18) != &DAT_016128d0) {
    piVar11 = (int *)(local_100 + -8);
                    /* catch() { ... } // from try @ 00b1ccd4 with catch @ 00b1d098 */
    do {
      iVar6 = *piVar11;
      cVar2 = '\x01';
      bVar4 = (bool)ExclusiveMonitorPass(piVar11,0x10);
      if (bVar4) {
        *piVar11 = iVar6 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar6 < 1) {
      operator_delete((undefined8 *)(local_100 + -0x18));
    }
  }
  if ((undefined8 *)(local_108 + -0x18) != &DAT_016128d0) {
    piVar11 = (int *)(local_108 + -8);
    do {
      iVar6 = *piVar11;
      cVar2 = '\x01';
      bVar4 = (bool)ExclusiveMonitorPass(piVar11,0x10);
      if (bVar4) {
        *piVar11 = iVar6 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar6 < 1) {
                    /* try { // try from 00b1d298 to 00c1d357 has its CatchHandler @ 00b1cb80 */
      operator_delete((undefined8 *)(local_108 + -0x18));
                    /* catch() { ... } // from try @ 00b1d268 with catch @ 00b1d29c */
    }
  }
  *(undefined4 *)(this + 0x1df4) = 0;
  *(undefined4 *)(this + 0x1de0) = 0x3e4ccccd;
  *(undefined4 *)(this + 0x1f78) = 0;
  puVar9 = operator_new__(200);
  pSVar7 = (Surface *)(puVar9 + 1);
  *puVar9 = 2;
  Surface::Surface(pSVar7);
                    /* try { // try from 00b1cb80 to 00c1cbe7 has its CatchHandler @ 00b1cb80
                       catch() { ... } // from try @ 00b1cb80 with catch @ 00b1cb80
                       catch() { ... } // from try @ 00b1cc20 with catch @ 00b1cb80
                       catch() { ... } // from try @ 00b1cc8c with catch @ 00b1cb80
                       catch() { ... } // from try @ 00b1cda0 with catch @ 00b1cb80
                       catch() { ... } // from try @ 00b1ce74 with catch @ 00b1cb80
                       catch() { ... } // from try @ 00b1d298 with catch @ 00b1cb80 */
  Surface::Surface((Surface *)(puVar9 + 0xd));
  *(Surface **)(this + 0xa8) = pSVar7;
  *(undefined4 *)(puVar9 + 8) = 2;
  uVar8 = GetApp();
  FUN_010f1568(&local_120,this + 0xd0);
  App::GetSmartFileName(&local_118,uVar8,&local_120);
  Surface::LoadFile(pSVar7,&local_118,0);
  if ((undefined8 *)(local_118 + -0x18) != &DAT_016128d0) {
    piVar11 = (int *)(local_118 + -8);
    do {
      iVar6 = *piVar11;
      cVar2 = '\x01';
      bVar4 = (bool)ExclusiveMonitorPass(piVar11,0x10);
      if (bVar4) {
        *piVar11 = iVar6 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar6 < 1) {
                    /* catch() { ... } // from try @ 00b1cd70 with catch @ 00b1d2b4 */
                    /* catch() { ... } // from try @ 00b1cd38 with catch @ 00b1d2b8 */
      operator_delete((undefined8 *)(local_118 + -0x18));
    }
  }
                    /* try { // try from 00b1cbe8 to 00c1cbfb has its CatchHandler @ 00b1d140 */
  if ((undefined8 *)(local_120 + -0x18) != &DAT_016128d0) {
    piVar11 = (int *)(local_120 + -8);
    do {
                    /* catch() { ... } // from try @ 00b1ce60 with catch @ 00b1d108 */
      iVar6 = *piVar11;
      cVar2 = '\x01';
      bVar4 = (bool)ExclusiveMonitorPass(piVar11,0x10);
      if (bVar4) {
        *piVar11 = iVar6 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar6 < 1) {
      operator_delete((undefined8 *)(local_120 + -0x18));
    }
  }
  lVar19 = *(long *)(this + 0xa8);
  *(undefined4 *)(lVar19 + 0x98) = 2;
  uVar8 = GetApp();
                    /* try { // try from 00b1cbfc to 00c1cc0f has its CatchHandler @ 00b1d144 */
  FUN_010f1568(&local_120,this + 0xd8);
                    /* try { // try from 00b1cc10 to 00c1cc1f has its CatchHandler @ 00b1d14c */
  App::GetSmartFileName(&local_118,uVar8,&local_120);
                    /* try { // try from 00b1cc20 to 00c1cc5b has its CatchHandler @ 00b1cb80 */
  Surface::LoadFile((Surface *)(lVar19 + 0x60),&local_118,0);
  if ((undefined8 *)(local_118 + -0x18) != &DAT_016128d0) {
    piVar11 = (int *)(local_118 + -8);
    do {
      iVar6 = *piVar11;
      cVar2 = '\x01';
      bVar4 = (bool)ExclusiveMonitorPass(piVar11,0x10);
      if (bVar4) {
        *piVar11 = iVar6 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar6 < 1) {
      operator_delete((undefined8 *)(local_118 + -0x18));
    }
  }
  if ((undefined8 *)(local_120 + -0x18) != &DAT_016128d0) {
                    /* catch() { ... } // from try @ 00b1cbe8 with catch @ 00b1d140 */
                    /* catch() { ... } // from try @ 00b1cbfc with catch @ 00b1d144 */
    piVar11 = (int *)(local_120 + -8);
                    /* catch() { ... } // from try @ 00b1cc10 with catch @ 00b1d14c */
    do {
      iVar6 = *piVar11;
      cVar2 = '\x01';
      bVar4 = (bool)ExclusiveMonitorPass(piVar11,0x10);
      if (bVar4) {
        *piVar11 = iVar6 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar6 < 1) {
      operator_delete((undefined8 *)(local_120 + -0x18));
    }
  }
  *(undefined4 *)(this + 0x1de4) = 0x3ecccccd;
                    /* try { // try from 00b1cc5c to 00c1cc67 has its CatchHandler @ 00b1d1a4 */
                    /* try { // try from 00b1cc70 to 00c1cc8b has its CatchHandler @ 00b1d1ac */
  lVar19 = 0;
  bVar4 = false;
  pBVar16 = this + 0x45c;
  pBVar15 = this;
  do {
                    /* try { // try from 00b1cc8c to 00c1ccbb has its CatchHandler @ 00b1cb80 */
    *(undefined4 *)(pBVar15 + 0x1df8) = 0;
    *(undefined4 *)(pBVar15 + 0x1f7c) = 0;
    if (bVar4) {
      uVar5 = RandomRange(1,3);
      bVar4 = true;
      *(undefined4 *)(pBVar15 + 0xf8) = uVar5;
    }
    else {
      iVar6 = Random(3);
                    /* try { // try from 00b1ccbc to 00c1cccf has its CatchHandler @ 00b1d208 */
      bVar4 = iVar6 == 0;
      *(int *)(pBVar15 + 0xf8) = iVar6;
    }
    GetScreenRect();
    fVar23 = local_124;
    fVar20 = local_12c;
                    /* try { // try from 00b1ccd4 to 00c1ccfb has its CatchHandler @ 00b1d098 */
    GetScreenRect();
    fVar3 = local_138;
    fVar22 = local_140;
    fVar23 = fVar23 - fVar20;
    fVar20 = (float)RandomRangeFloat(fVar23 * 0.1,fVar23 * 0.7);
                    /* try { // try from 00b1ccfc to 00c1cd0f has its CatchHandler @ 00b1d20c */
    *(float *)(pBVar15 + 0x278) = fVar20 * ((fVar3 - fVar22) / fVar23);
    iVar6 = Random(2);
    this[lVar19 + 0x3f8] = (Background_Jungle)(iVar6 != 0);
    uVar21 = RandomRangeFloat(1.0,1.0);
    uVar5 = 0x3fe00000;
    if (*(int *)(pBVar15 + 0xf8) != 0) {
      uVar5 = uVar21;
    }
                    /* try { // try from 00b1cd38 to 00c1cd43 has its CatchHandler @ 00b1d2b8 */
    GetScreenRect();
    iVar6 = *(int *)(*(long *)(this + 0xa8) + 0x28);
    *(undefined4 *)(pBVar16 + -4) = uVar5;
    *(undefined4 *)pBVar16 = uVar5;
    uVar5 = RandomRangeFloat(0.0,((local_148 - local_150) / (float)iVar6) * 2304.0);
                    /* try { // try from 00b1cd70 to 00c1cd9f has its CatchHandler @ 00b1d2b4 */
    *(undefined4 *)(pBVar15 + 0x758) = uVar5;
    lVar19 = lVar19 + 1;
    pBVar15 = pBVar15 + 4;
    pBVar16 = pBVar16 + 8;
  } while (lVar19 < 0x60);
  pBVar16 = this + 0x27c;
  pBVar15 = this + 0x464;
  lVar19 = 1;
  lVar13 = 2;
  lVar14 = lVar13;
  pBVar12 = pBVar15;
  pBVar10 = pBVar16;
LAB_00b1cda4:
  do {
    fVar22 = *(float *)(pBVar16 + -4);
    if (*(float *)pBVar16 < fVar22) {
      uVar21 = *(undefined4 *)(pBVar15 + -0xc);
      uVar5 = *(undefined4 *)(pBVar16 + -0x184);
      pBVar17 = pBVar15 + -8;
      uVar1 = *(undefined4 *)pBVar17;
      lVar13 = lVar13 + -1;
      *(undefined4 *)(pBVar16 + -0x184) = *(undefined4 *)(pBVar16 + -0x180);
      *(undefined4 *)(pBVar16 + -0x180) = uVar5;
      *(float *)(pBVar16 + -4) = *(float *)pBVar16;
      *(float *)pBVar16 = fVar22;
      *(undefined4 *)(pBVar15 + -0xc) = *(undefined4 *)(pBVar15 + -4);
      *(undefined4 *)pBVar17 = *(undefined4 *)pBVar15;
      *(undefined4 *)(pBVar15 + -4) = uVar21;
      *(undefined4 *)pBVar15 = uVar1;
                    /* try { // try from 00b1ce08 to 00c1ce1b has its CatchHandler @ 00b1d2a4 */
      pBVar15 = pBVar17;
      pBVar16 = pBVar16 + -4;
      if (1 < lVar13) goto LAB_00b1cda4;
    }
    lVar19 = lVar19 + 1;
    lVar13 = lVar14 + 1;
    pBVar16 = pBVar10 + 4;
                    /* try { // try from 00b1ce1c to 00c1ce2f has its CatchHandler @ 00b1d0d0 */
    pBVar15 = pBVar12 + 8;
    lVar14 = lVar13;
    pBVar12 = pBVar15;
    pBVar10 = pBVar16;
    if (lVar19 == 0x60) {
      puVar9 = operator_new__(0x158);
      pSVar18 = (SurfaceAnim *)(puVar9 + 1);
      *puVar9 = 3;
      SurfaceAnim::SurfaceAnim(pSVar18);
                    /* try { // try from 00b1ce4c to 00c1ce5f has its CatchHandler @ 00b1d2a8 */
      SurfaceAnim::SurfaceAnim((SurfaceAnim *)(puVar9 + 0xf));
                    /* try { // try from 00b1ce60 to 00c1ce73 has its CatchHandler @ 00b1d108 */
      SurfaceAnim::SurfaceAnim((SurfaceAnim *)(puVar9 + 0x1d));
      *(SurfaceAnim **)(this + 0xb0) = pSVar18;
      lVar19 = 0;
                    /* try { // try from 00b1ce74 to 00c1d22f has its CatchHandler @ 00b1cb80 */
      while( true ) {
        *(undefined4 *)((Surface *)(pSVar18 + lVar19 * 0x70) + 0x38) = 2;
        uVar8 = GetApp();
        FUN_010f1568(&local_160,this + lVar19 * 8 + 0xe0);
        App::GetSmartFileName(&local_158,uVar8,&local_160);
        Surface::LoadFile((Surface *)(pSVar18 + lVar19 * 0x70),&local_158,0);
        if ((undefined8 *)(local_158 + -0x18) != &DAT_016128d0) {
          piVar11 = (int *)(local_158 + -8);
          do {
            iVar6 = *piVar11;
            cVar2 = '\x01';
            bVar4 = (bool)ExclusiveMonitorPass(piVar11,0x10);
            if (bVar4) {
              *piVar11 = iVar6 + -1;
              cVar2 = ExclusiveMonitorsStatus();
            }
          } while (cVar2 != '\0');
          if (iVar6 < 1) {
            operator_delete((undefined8 *)(local_158 + -0x18));
          }
        }
        if ((undefined8 *)(local_160 + -0x18) != &DAT_016128d0) {
          piVar11 = (int *)(local_160 + -8);
          do {
            iVar6 = *piVar11;
            cVar2 = '\x01';
            bVar4 = (bool)ExclusiveMonitorPass(piVar11,0x10);
            if (bVar4) {
              *piVar11 = iVar6 + -1;
              cVar2 = ExclusiveMonitorsStatus();
            }
          } while (cVar2 != '\0');
          if (iVar6 < 1) {
            operator_delete((undefined8 *)(local_160 + -0x18));
          }
        }
        SurfaceAnim::SetupAnim((SurfaceAnim *)(*(long *)(this + 0xb0) + lVar19 * 0x70),1,1);
        lVar19 = lVar19 + 1;
        if (2 < lVar19) break;
        pSVar18 = *(SurfaceAnim **)(this + 0xb0);
      }
      *(undefined4 *)(this + 0x1de8) = 0x40200000;
      *(undefined4 *)(this + 0x20fc) = 0;
      pSVar7 = operator_new(0x60);
      Surface::Surface(pSVar7);
      *(Surface **)(this + 0xc0) = pSVar7;
      *(undefined4 *)(pSVar7 + 0x38) = 2;
      uVar8 = GetApp();
      FUN_010edbf8(&local_170,"game/jungle_forground.rttex",auStack_178);
      App::GetSmartFileName(&local_168,uVar8,&local_170);
      Surface::LoadFile(pSVar7,&local_168,0);
      if ((undefined8 *)(local_168 + -0x18) != &DAT_016128d0) {
        piVar11 = (int *)(local_168 + -8);
        do {
          iVar6 = *piVar11;
          cVar2 = '\x01';
          bVar4 = (bool)ExclusiveMonitorPass(piVar11,0x10);
          if (bVar4) {
            *piVar11 = iVar6 + -1;
            cVar2 = ExclusiveMonitorsStatus();
          }
        } while (cVar2 != '\0');
                    /* catch() { ... } // from try @ 00b1d5d0 with catch @ 00b1d6a0 */
        if (iVar6 < 1) {
                    /* catch() { ... } // from try @ 00b1d5e4 with catch @ 00b1d6a8 */
          operator_delete((undefined8 *)(local_168 + -0x18));
        }
      }
      if ((undefined8 *)(local_170 + -0x18) != &DAT_016128d0) {
        piVar11 = (int *)(local_170 + -8);
        do {
          iVar6 = *piVar11;
          cVar2 = '\x01';
          bVar4 = (bool)ExclusiveMonitorPass(piVar11,0x10);
          if (bVar4) {
            *piVar11 = iVar6 + -1;
            cVar2 = ExclusiveMonitorsStatus();
          }
        } while (cVar2 != '\0');
        if (iVar6 < 1) {
          operator_delete((undefined8 *)(local_170 + -0x18));
        }
      }
      lVar19 = 0;
      lVar13 = 0;
      pBVar16 = this;
      do {
        uVar5 = Random(1);
        *(undefined4 *)(pBVar16 + 0x8e0) = uVar5;
        uVar5 = RandomRangeFloat(0.0,8.0);
        *(undefined4 *)(pBVar16 + 0xce0) = uVar5;
        uVar5 = RandomRangeFloat(-96.0,96.0);
        *(undefined4 *)(pBVar16 + 0x19e0) = uVar5;
        iVar6 = Random(2);
        this[lVar19 + 0x10e0] = (Background_Jungle)(iVar6 != 0);
        uVar5 = RandomRangeFloat(0.75,1.75);
        lVar19 = lVar19 + 1;
        pBVar16 = pBVar16 + 4;
        *(undefined4 *)(this + lVar13 + 0x11e0) = uVar5;
        *(undefined4 *)(this + lVar13 + 0x11e4) = uVar5;
        lVar13 = lVar13 + 8;
      } while (lVar19 < 0x100);
      puVar9 = operator_new__(0x78);
      pSVar18 = (SurfaceAnim *)(puVar9 + 1);
      *puVar9 = 1;
      SurfaceAnim::SurfaceAnim(pSVar18);
      *(SurfaceAnim **)(this + 0xb8) = pSVar18;
      *(undefined4 *)(puVar9 + 8) = 2;
      uVar8 = GetApp();
      FUN_010f1568(&local_188,this + 0x8d8);
      App::GetSmartFileName(&local_180,uVar8,&local_188);
                    /* try { // try from 00b1d580 to 00c1d5cf has its CatchHandler @ 00b1d580
                       catch() { ... } // from try @ 00b1d580 with catch @ 00b1d580
                       catch() { ... } // from try @ 00b1d5f8 with catch @ 00b1d580 */
      Surface::LoadFile((Surface *)pSVar18,&local_180,0);
      if ((undefined8 *)(local_180 + -0x18) != &DAT_016128d0) {
        piVar11 = (int *)(local_180 + -8);
        do {
          iVar6 = *piVar11;
          cVar2 = '\x01';
          bVar4 = (bool)ExclusiveMonitorPass(piVar11,0x10);
          if (bVar4) {
            *piVar11 = iVar6 + -1;
            cVar2 = ExclusiveMonitorsStatus();
          }
        } while (cVar2 != '\0');
        if (iVar6 < 1) {
          operator_delete((undefined8 *)(local_180 + -0x18));
        }
      }
      if ((undefined8 *)(local_188 + -0x18) != &DAT_016128d0) {
        piVar11 = (int *)(local_188 + -8);
        do {
          iVar6 = *piVar11;
          cVar2 = '\x01';
          bVar4 = (bool)ExclusiveMonitorPass(piVar11,0x10);
          if (bVar4) {
            *piVar11 = iVar6 + -1;
            cVar2 = ExclusiveMonitorsStatus();
          }
        } while (cVar2 != '\0');
        if (iVar6 < 1) {
          operator_delete((undefined8 *)(local_188 + -0x18));
        }
      }
      SurfaceAnim::SetupAnim(*(SurfaceAnim **)(this + 0xb8),1,1);
      *(undefined4 *)(this + 0x2100) = 0;
      *(undefined4 *)(this + 0x28) = 0x3f800000;
      *(undefined4 *)(this + 0x2c) = 0x3f800000;
                    /* try { // try from 00b1d5d0 to 00c1d5e3 has its CatchHandler @ 00b1d6a0 */
      if (___stack_chk_guard != local_a8) {
                    /* WARNING: Subroutine does not return */
        __stack_chk_fail();
      }
                    /* try { // try from 00b1d5e4 to 00c1d5f7 has its CatchHandler @ 00b1d6a8 */
                    /* try { // try from 00b1d5f8 to 00c1d70b has its CatchHandler @ 00b1d580 */
      return;
    }
  } while( true );
}
