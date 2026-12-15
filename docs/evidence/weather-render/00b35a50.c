/* WARNING: Removing unreachable block (ram,0x00b363c0) */
/* WARNING: Removing unreachable block (ram,0x00b36380) */
/* WARNING: Removing unreachable block (ram,0x00b36340) */
/* WARNING: Removing unreachable block (ram,0x00b36300) */
/* WARNING: Removing unreachable block (ram,0x00b362c0) */
/* WARNING: Removing unreachable block (ram,0x00b36280) */
/* WARNING: Removing unreachable block (ram,0x00b36240) */
/* WARNING: Removing unreachable block (ram,0x00b36260) */
/* WARNING: Removing unreachable block (ram,0x00b362a0) */
/* WARNING: Removing unreachable block (ram,0x00b362e0) */
/* WARNING: Removing unreachable block (ram,0x00b36320) */
/* WARNING: Removing unreachable block (ram,0x00b36360) */
/* WARNING: Removing unreachable block (ram,0x00b363a0) */
/* WARNING: Removing unreachable block (ram,0x00b363e0) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Wolf::Background_Wolf() */

void __thiscall Background_Wolf::Background_Wolf(Background_Wolf *this)

{
  SurfaceAnim *this_00;
  SurfaceAnim *this_01;
  SurfaceAnim *this_02;
  int iVar1;
  char cVar2;
  bool bVar3;
  undefined8 uVar4;
  undefined8 *puVar5;
  int *piVar6;
  vector<WolfHead,std::allocator<WolfHead>> *this_03;
  Surface *pSVar7;
  long lVar8;
  float fVar9;
  undefined1 auStack_180 [8];
  long local_178;
  long local_170;
  undefined1 auStack_168 [8];
  long local_160;
  long local_158;
  undefined1 auStack_150 [8];
  long local_148;
  long local_140;
  undefined1 auStack_138 [8];
  long local_130;
  long local_128;
  undefined1 auStack_120 [8];
  long local_118;
  long local_110;
  undefined1 auStack_108 [8];
  long local_100;
  long local_f8;
  undefined1 auStack_f0 [8];
  long local_e8;
  long local_e0 [2];
  float local_d0;
  undefined4 uStack_cc;
  undefined4 uStack_c8;
  uint uStack_c4;
  undefined4 local_c0;
  undefined1 uStack_bc;
  undefined1 uStack_bb;
  undefined2 uStack_ba;
  float local_b8;
  undefined4 uStack_b4;
  undefined4 uStack_b0;
  uint uStack_ac;
  undefined4 local_a8;
  undefined1 uStack_a4;
  undefined1 uStack_a3;
  undefined2 uStack_a2;
  float local_a0;
  undefined4 uStack_9c;
  undefined4 uStack_98;
  uint uStack_94;
  undefined4 local_90;
  undefined1 uStack_8c;
  undefined1 uStack_8b;
  undefined2 uStack_8a;
  long local_88;

                    /* catch() { ... } // from try @ 00b35094 with catch @ 00b35a54 */
                    /* catch() { ... } // from try @ 00b350a8 with catch @ 00b35a5c */
                    /* catch() { ... } // from try @ 00b350b4 with catch @ 00b35a64 */
  local_88 = ___stack_chk_guard;
  Background::Background((Background *)this);
  *(undefined ***)this = &PTR__Background_Wolf_0147f560;
  this_03 = (vector<WolfHead,std::allocator<WolfHead>> *)(this + 0xa0);
  *(undefined8 *)this_03 = 0;
  this_00 = (SurfaceAnim *)(this + 0xb8);
                    /* catch() { ... } // from try @ 00b350fc with catch @ 00b35aac */
  *(undefined8 *)(this + 0xa8) = 0;
  *(undefined8 *)(this + 0xb0) = 0;
  SurfaceAnim::SurfaceAnim(this_00);
  this_01 = (SurfaceAnim *)(this + 0x128);
  SurfaceAnim::SurfaceAnim(this_01);
  this_02 = (SurfaceAnim *)(this + 0x198);
  SurfaceAnim::SurfaceAnim(this_02);
  pSVar7 = (Surface *)(this + 0x210);
  Surface::Surface(pSVar7);
  *(undefined8 *)(this + 0x280) = 0;
  *(undefined8 *)(this + 0x278) = 0;
                    /* catch() { ... } // from try @ 00b351d4 with catch @ 00b35ae4 */
  *(undefined8 *)(this + 0x270) = 0;
  this[0x19] = (Background_Wolf)0x0;
                    /* catch() { ... } // from try @ 00b35218 with catch @ 00b35aec */
  *(undefined4 *)(this + 0x248) = 0;
                    /* catch() { ... } // from try @ 00b35228 with catch @ 00b35af4 */
  Surface::SetSmoothing(pSVar7,true);
  uVar4 = GetApp();
  FUN_010edbf8(&local_e8,"game/new_sky.rttex",auStack_f0);
  App::GetSmartFileName(local_e0,uVar4,&local_e8);
  Surface::LoadFile(pSVar7,local_e0,0);
                    /* catch() { ... } // from try @ 00b352fc with catch @ 00b35b3c */
                    /* catch() { ... } // from try @ 00b35398 with catch @ 00b35b44 */
                    /* catch() { ... } // from try @ 00b353d4 with catch @ 00b35b4c */
  if ((undefined8 *)(local_e0[0] + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_e0[0] + -8);
    do {
      iVar1 = *piVar6;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar6,0x10);
      if (bVar3) {
        *piVar6 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
                    /* try { // try from 00b3624c to 00c362b7 has its CatchHandler @ 00b368c4 */
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_e0[0] + -0x18));
    }
  }
  if ((undefined8 *)(local_e8 + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_e8 + -8);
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
      operator_delete((undefined8 *)(local_e8 + -0x18));
    }
  }
  *(undefined4 *)(this + 0x1d0) = 1;
                    /* try { // try from 00b35b70 to 00c35b7b has its CatchHandler @ 00b35d2c */
  Surface::SetSmoothing((Surface *)this_02,true);
  uVar4 = GetApp();
  FUN_010edbf8(&local_100,"game/sky_wlf.rttex",auStack_108);
  App::GetSmartFileName(&local_f8,uVar4,&local_100);
                    /* try { // try from 00b35ba8 to 00c35bd7 has its CatchHandler @ 00b35bdc */
  Surface::LoadFile((Surface *)this_02,&local_f8,0);
  if ((undefined8 *)(local_f8 + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_f8 + -8);
    do {
                    /* try { // try from 00b360a0 to 00c360b3 has its CatchHandler @ 00b36b18 */
      iVar1 = *piVar6;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar6,0x10);
      if (bVar3) {
        *piVar6 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_f8 + -0x18));
    }
  }
  if ((undefined8 *)(local_100 + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_100 + -8);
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
                    /* try { // try from 00b362b8 to 00c362e7 has its CatchHandler @ 00b35d30 */
      operator_delete((undefined8 *)(local_100 + -0x18));
    }
  }
                    /* try { // try from 00b35bd8 to 00c35d2f has its CatchHandler @ 00b34f94 */
                    /* catch() { ... } // from try @ 00b35ba8 with catch @ 00b35bdc */
  SurfaceAnim::SetupAnim(this_02,1,1);
                    /* catch() { ... } // from try @ 00b354d8 with catch @ 00b35be0 */
  *(undefined4 *)(this + 0xf0) = 2;
  uVar4 = GetApp();
                    /* catch() { ... } // from try @ 00b354a8 with catch @ 00b35bec */
  FUN_010edbf8(&local_118,"game/moon.rttex",auStack_120);
  App::GetSmartFileName(&local_110,uVar4,&local_118);
  Surface::LoadFile((Surface *)this_00,&local_110,0);
  if ((undefined8 *)(local_110 + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_110 + -8);
    do {
                    /* try { // try from 00b360e8 to 00c360fb has its CatchHandler @ 00b36b20 */
      iVar1 = *piVar6;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar6,0x10);
      if (bVar3) {
        *piVar6 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_110 + -0x18));
    }
  }
                    /* catch() { ... } // from try @ 00b35448 with catch @ 00b35c38 */
                    /* catch() { ... } // from try @ 00b35410 with catch @ 00b35c3c */
  if ((undefined8 *)(local_118 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 00b36100 to 00c3611f has its CatchHandler @ 00b36b28 */
    piVar6 = (int *)(local_118 + -8);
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
      operator_delete((undefined8 *)(local_118 + -0x18));
                    /* try { // try from 00b362fc to 00c36323 has its CatchHandler @ 00b36934 */
    }
  }
  SurfaceAnim::SetupAnim(this_00,1,1);
  *(undefined4 *)(this + 0x160) = 2;
  uVar4 = GetApp();
  FUN_010edbf8(&local_130,"game/stars.rttex",auStack_138);
  App::GetSmartFileName(&local_128,uVar4,&local_130);
  Surface::LoadFile((Surface *)this_01,&local_128,0);
  if ((undefined8 *)(local_128 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 00b36120 to 00c3615b has its CatchHandler @ 00b35d30 */
    piVar6 = (int *)(local_128 + -8);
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
      operator_delete((undefined8 *)(local_128 + -0x18));
    }
  }
  if ((undefined8 *)(local_130 + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_130 + -8);
    do {
      iVar1 = *piVar6;
                    /* try { // try from 00b3615c to 00c36173 has its CatchHandler @ 00b36b70 */
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar6,0x10);
      if (bVar3) {
        *piVar6 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_130 + -0x18));
    }
  }
  SurfaceAnim::SetupAnim(this_01,4,4);
  puVar5 = operator_new__(0x128);
  pSVar7 = (Surface *)(puVar5 + 1);
  *puVar5 = 3;
  Surface::Surface(pSVar7);
  Surface::Surface((Surface *)(puVar5 + 0xd));
  Surface::Surface((Surface *)(puVar5 + 0x19));
  *(Surface **)(this + 0x208) = pSVar7;
  *(undefined4 *)(puVar5 + 8) = 2;
  *(undefined4 *)(puVar5 + 0x14) = 2;
  *(undefined4 *)(puVar5 + 0x20) = 2;
  uVar4 = GetApp();
                    /* catch() { ... } // from try @ 00b35b70 with catch @ 00b35d2c */
                    /* try { // try from 00b35d30 to 00c35d87 has its CatchHandler @ 00b35d30
                       catch() { ... } // from try @ 00b35d30 with catch @ 00b35d30
                       catch() { ... } // from try @ 00b35da4 with catch @ 00b35d30
                       catch() { ... } // from try @ 00b35e1c with catch @ 00b35d30
                       catch() { ... } // from try @ 00b35e3c with catch @ 00b35d30
                       catch() { ... } // from try @ 00b35e98 with catch @ 00b35d30
                       catch() { ... } // from try @ 00b35ed8 with catch @ 00b35d30
                       catch() { ... } // from try @ 00b35f70 with catch @ 00b35d30
                       catch() { ... } // from try @ 00b35fb4 with catch @ 00b35d30
                       catch() { ... } // from try @ 00b36120 with catch @ 00b35d30
                       catch() { ... } // from try @ 00b361d4 with catch @ 00b35d30
                       catch() { ... } // from try @ 00b362b8 with catch @ 00b35d30
                       catch() { ... } // from try @ 00b363c8 with catch @ 00b35d30
                       catch() { ... } // from try @ 00b36404 with catch @ 00b35d30
                       catch() { ... } // from try @ 00b36c84 with catch @ 00b35d30 */
  FUN_010edbf8(&local_148,"game/hills3.rttex",auStack_150);
  App::GetSmartFileName(&local_140,uVar4,&local_148);
  Surface::LoadFile(pSVar7,&local_140,0);
  if ((undefined8 *)(local_140 + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_140 + -8);
    do {
      iVar1 = *piVar6;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar6,0x10);
      if (bVar3) {
        *piVar6 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
                    /* try { // try from 00b36184 to 00c36197 has its CatchHandler @ 00b36ba8 */
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_140 + -0x18));
    }
  }
  if ((undefined8 *)(local_148 + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_148 + -8);
                    /* try { // try from 00b36198 to 00c361ab has its CatchHandler @ 00b36bb0 */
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
      operator_delete((undefined8 *)(local_148 + -0x18));
    }
  }
  lVar8 = *(long *)(this + 0x208);
  uVar4 = GetApp();
                    /* try { // try from 00b35d88 to 00c35d97 has its CatchHandler @ 00b369a4 */
  FUN_010edbf8(&local_160,"game/hills2.rttex",auStack_168);
                    /* try { // try from 00b35d98 to 00c35da3 has its CatchHandler @ 00b369ac */
  App::GetSmartFileName(&local_158,uVar4,&local_160);
                    /* try { // try from 00b35da4 to 00c35dfb has its CatchHandler @ 00b35d30 */
  Surface::LoadFile((Surface *)(lVar8 + 0x60),&local_158,0);
  if ((undefined8 *)(local_158 + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_158 + -8);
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
                    /* try { // try from 00b36398 to 00c363c7 has its CatchHandler @ 00b36cdc */
      operator_delete((undefined8 *)(local_158 + -0x18));
    }
  }
  if ((undefined8 *)(local_160 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 00b361d4 to 00c36233 has its CatchHandler @ 00b35d30 */
    piVar6 = (int *)(local_160 + -8);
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
      operator_delete((undefined8 *)(local_160 + -0x18));
    }
  }
  lVar8 = *(long *)(this + 0x208);
  uVar4 = GetApp();
  FUN_010edbf8(&local_178,"game/hills1.rttex",auStack_180);
                    /* try { // try from 00b35dfc to 00c35e0f has its CatchHandler @ 00b36a04 */
  App::GetSmartFileName(&local_170,uVar4,&local_178);
                    /* try { // try from 00b35e10 to 00c35e1b has its CatchHandler @ 00b36a0c */
  Surface::LoadFile((Surface *)(lVar8 + 0xc0),&local_170,0);
                    /* try { // try from 00b35e1c to 00c35e37 has its CatchHandler @ 00b35d30 */
  if ((undefined8 *)(local_170 + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_170 + -8);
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
      operator_delete((undefined8 *)(local_170 + -0x18));
    }
  }
  if ((undefined8 *)(local_178 + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_178 + -8);
    do {
      iVar1 = *piVar6;
                    /* try { // try from 00b36234 to 00c36247 has its CatchHandler @ 00b36be8 */
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar6,0x10);
      if (bVar3) {
        *piVar6 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
                    /* try { // try from 00b363ec to 00c36403 has its CatchHandler @ 00b36c8c */
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_178 + -0x18));
    }
  }
                    /* try { // try from 00b35e38 to 00c35e3b has its CatchHandler @ 00b36a44 */
  *(undefined4 *)(this + 0x28) = 0x3f800000;
  *(undefined4 *)(this + 0x2c) = 0x3f800000;
                    /* try { // try from 00b35e3c to 00c35e47 has its CatchHandler @ 00b35d30 */
  *(undefined4 *)(this + 0x1c) = 0x3f800000;
  uStack_8b = 0;
                    /* try { // try from 00b35e48 to 00c35e5b has its CatchHandler @ 00b36a58 */
  local_90 = RandomRangeFloat(0.0,5.0);
                    /* try { // try from 00b35e5c to 00c35e67 has its CatchHandler @ 00b36a60 */
  fVar9 = (float)RandomRangeFloat(0.0,1024.0);
  local_a0 = fVar9;
                    /* try { // try from 00b35e68 to 00c35e97 has its CatchHandler @ 00b3688c */
  uStack_9c = RandomRangeFloat(256.0,1024.0);
  uStack_94 = RandomRangeFloat(0.5,1.0);
                    /* try { // try from 00b35e98 to 00c35ec3 has its CatchHandler @ 00b35d30 */
  uStack_98 = 0;
  uStack_8c = fVar9 < 512.0;
  puVar5 = *(undefined8 **)(this + 0xa8);
  if (puVar5 == *(undefined8 **)(this + 0xb0)) {
    std::vector<WolfHead,std::allocator<WolfHead>>::_M_emplace_back_aux<WolfHead>
              (this_03,(WolfHead *)&local_a0);
  }
  else {
    puVar5[2] = CONCAT26(uStack_8a,CONCAT15(uStack_8b,CONCAT14(uStack_8c,local_90)));
                    /* try { // try from 00b35ec4 to 00c35ed7 has its CatchHandler @ 00b36a98 */
    puVar5[1] = (ulong)uStack_94 << 0x20;
    *puVar5 = CONCAT44(uStack_9c,local_a0);
    *(long *)(this + 0xa8) = *(long *)(this + 0xa8) + 0x18;
                    /* try { // try from 00b35ed8 to 00c35f23 has its CatchHandler @ 00b35d30 */
  }
  uStack_a3 = 0;
  local_a8 = RandomRangeFloat(0.0,5.0);
  fVar9 = (float)RandomRangeFloat(0.0,1024.0);
  local_b8 = fVar9;
  uStack_b4 = RandomRangeFloat(256.0,1024.0);
                    /* try { // try from 00b35f24 to 00c35f37 has its CatchHandler @ 00b36ad0 */
  uStack_ac = RandomRangeFloat(0.5,1.0);
  uStack_a4 = fVar9 < 512.0;
                    /* try { // try from 00b35f3c to 00c35f6f has its CatchHandler @ 00b3696c */
  uStack_b0 = 0;
  puVar5 = *(undefined8 **)(this + 0xa8);
  if (puVar5 == *(undefined8 **)(this + 0xb0)) {
                    /* try { // try from 00b35f70 to 00c35f87 has its CatchHandler @ 00b35d30 */
    std::vector<WolfHead,std::allocator<WolfHead>>::_M_emplace_back_aux<WolfHead>
              (this_03,(WolfHead *)&local_b8);
  }
  else {
    puVar5[2] = CONCAT26(uStack_a2,CONCAT15(uStack_a3,CONCAT14(uStack_a4,local_a8)));
    puVar5[1] = (ulong)uStack_ac << 0x20;
    *puVar5 = CONCAT44(uStack_b4,local_b8);
    *(long *)(this + 0xa8) = *(long *)(this + 0xa8) + 0x18;
  }
  uStack_bb = 0;
  local_c0 = RandomRangeFloat(0.0,5.0);
                    /* try { // try from 00b35f88 to 00c35f9b has its CatchHandler @ 00b36ad8 */
  fVar9 = (float)RandomRangeFloat(0.0,1024.0);
  local_d0 = fVar9;
                    /* try { // try from 00b35f9c to 00c35fb3 has its CatchHandler @ 00b36ae0 */
  uStack_cc = RandomRangeFloat(256.0,1024.0);
                    /* try { // try from 00b35fb4 to 00c3609f has its CatchHandler @ 00b35d30 */
  uStack_c4 = RandomRangeFloat(0.5,1.0);
  uStack_bc = fVar9 < 512.0;
  uStack_c8 = 0;
  puVar5 = *(undefined8 **)(this + 0xa8);
  if (puVar5 == *(undefined8 **)(this + 0xb0)) {
    std::vector<WolfHead,std::allocator<WolfHead>>::_M_emplace_back_aux<WolfHead>
              (this_03,(WolfHead *)&local_d0);
  }
  else {
    puVar5[2] = CONCAT26(uStack_ba,CONCAT15(uStack_bb,CONCAT14(uStack_bc,local_c0)));
    puVar5[1] = (ulong)uStack_c4 << 0x20;
    *puVar5 = CONCAT44(uStack_cc,local_d0);
    *(long *)(this + 0xa8) = *(long *)(this + 0xa8) + 0x18;
  }
  if (___stack_chk_guard != local_88) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
  return;
}
