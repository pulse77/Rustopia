/* WARNING: Removing unreachable block (ram,0x00b33b70) */
/* WARNING: Removing unreachable block (ram,0x00b33b3c) */
/* WARNING: Removing unreachable block (ram,0x00b33bd8) */
/* WARNING: Removing unreachable block (ram,0x00b33ba4) */
/* WARNING: Removing unreachable block (ram,0x00b33d10) */
/* WARNING: Removing unreachable block (ram,0x00b33cdc) */
/* WARNING: Removing unreachable block (ram,0x00b33d78) */
/* WARNING: Removing unreachable block (ram,0x00b33d44) */
/* WARNING: Removing unreachable block (ram,0x00b33dac) */
/* WARNING: Removing unreachable block (ram,0x00b33de0) */
/* WARNING: Removing unreachable block (ram,0x00b33c74) */
/* WARNING: Removing unreachable block (ram,0x00b33ca8) */
/* WARNING: Removing unreachable block (ram,0x00b33c0c) */
/* WARNING: Removing unreachable block (ram,0x00b33c40) */
/* WARNING: Removing unreachable block (ram,0x00b33ad4) */
/* WARNING: Removing unreachable block (ram,0x00b33b08) */
/* WARNING: Removing unreachable block (ram,0x00b347ec) */
/* WARNING: Removing unreachable block (ram,0x00b33834) */
/* WARNING: Removing unreachable block (ram,0x00b337f0) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* SteamManager::Update(World*) */

void __thiscall SteamManager::Update(SteamManager *this,World *param_1)

{
  byte bVar1;
  byte bVar2;
  char cVar3;
  ushort uVar4;
  char cVar5;
  char cVar6;
  bool bVar7;
  short sVar8;
  int iVar9;
  uint uVar10;
  BaseApp *pBVar11;
  Tile *this_00;
  long lVar12;
  Tile *this_01;
  ulong uVar13;
  long *plVar14;
  undefined8 *puVar15;
  uint uVar16;
  int *piVar17;
  char *pcVar18;
  long lVar19;
  uint *puVar20;
  uint *puVar21;
  byte *pbVar22;
  byte bVar23;
  long lVar24;
  long lVar25;
  int iVar26;
  undefined8 uVar27;
  int iVar28;
  ulong local_198;
  long local_190;
  long local_188;
  long local_180;
  long local_178;
  long local_170;
  long local_168;
  long local_160;
  long local_158;
  long local_150;
  long local_148;
  long local_140;
  long local_138;
  long local_130;
  long local_128;
  long local_120;
  long local_118;
  long local_110;
  long local_108;
  long local_100;
  long local_f8;
  long local_f0;
  long local_e8;
  long local_e0;
  long local_d8;
  long local_d0;
  undefined1 auStack_c8 [8];
  long local_c0;
  undefined4 local_b4;
  long local_a8;

                    /* catch() { ... } // from try @ 00b3369c with catch @ 00b33744 */
  local_a8 = ___stack_chk_guard;
                    /* catch() { ... } // from try @ 00b336b0 with catch @ 00b3374c */
  pBVar11 = (BaseApp *)GetBaseApp();
  BaseApp::GetActiveTimingSystem(pBVar11);
  iVar9 = GetTick();
  iVar26 = *(int *)(this + 8);
  if (1000 < (uint)(iVar9 - iVar26)) {
    iVar26 = iVar9 + -1000;
    *(int *)(this + 8) = iVar26;
  }
  local_b4 = 0;
  if (100 < (uint)(iVar9 - iVar26)) {
                    /* try { // try from 00b337b4 to 00c337db has its CatchHandler @ 00b337b4
                       catch() { ... } // from try @ 00b337b4 with catch @ 00b337b4
                       catch() { ... } // from try @ 00b33800 with catch @ 00b337b4 */
    do {
      lVar25 = 0;
      *(int *)(this + 8) = iVar26 + 100;
      do {
                    /* try { // try from 00b33e24 to 00c33e37 has its CatchHandler @ 00b34128 */
        if (*(char *)(*(long *)(this + 0x10) + lVar25 * 0xc + 9) == '\0') goto LAB_00b34d84;
        lVar24 = lVar25 * 0xc;
        piVar17 = (int *)(*(long *)(this + 0x10) + lVar24);
        this_00 = (Tile *)WorldTileMap::GetTileSafe
                                    ((WorldTileMap *)(param_1 + 0x10),*piVar17,piVar17[1]);
        lVar12 = GetWorldRenderer();
                    /* try { // try from 00b33e4c to 00c33e57 has its CatchHandler @ 00b34130 */
        iVar26 = *(int *)(*(long *)(this + 0x10) + lVar24);
        iVar28 = ((int *)(*(long *)(this + 0x10) + lVar24))[1];
                    /* try { // try from 00b33e58 to 00c33e63 has its CatchHandler @ 00b34168 */
        uVar27 = RandomRangeFloat(0.0,360.0);
        ParticleSystem::Add((ParticleSystem *)((float)iVar26 * 32.0 + 16.0),
                            (float)iVar28 * 32.0 + 16.0,uVar27,0,0,lVar12 + 200,0x14,0);
                    /* try { // try from 00b33e9c to 00c33ea7 has its CatchHandler @ 00b341e4 */
        lVar12 = *(long *)(this + 0x10);
        pcVar18 = (char *)(lVar12 + lVar24 + 10);
                    /* try { // try from 00b33ea8 to 00c33ebb has its CatchHandler @ 00b341ec */
        if (*pcVar18 == '\0') {
          lVar24 = 0;
          bVar23 = 0;
LAB_00b33f6c:
          do {
            piVar17 = (int *)(lVar12 + lVar25 * 0xc);
            this_01 = (Tile *)WorldTileMap::GetTileSafe
                                        ((WorldTileMap *)(param_1 + 0x10),
                                         (int)(char)(&DAT_011285ec)[lVar24] + *piVar17,
                                         (int)(char)(&DAT_011285f0)[lVar24] + piVar17[1]);
            if ((this_01 == (Tile *)0x0) ||
               (uVar13 = Tile::AcceptsSteam(this_01), (uVar13 & 1) == 0)) goto LAB_00b34094;
            sVar8 = Tile::GetItemID(this_01);
            if ((sVar8 == 0xeba) || (sVar8 = Tile::GetItemID(this_01), sVar8 == 0xebc)) {
              bVar7 = lVar24 == 3;
LAB_00b34088:
                    /* catch() { ... } // from try @ 00b33ec0 with catch @ 00b3408c */
              *(bool *)((long)&local_b4 + lVar24) = bVar7;
            }
            else {
              sVar8 = Tile::GetItemID(this_01);
              uVar16 = (uint)lVar24;
              if (sVar8 == 0xeb8) {
                if (((byte)this_01[8] >> 6 & 1) == 0) {
                  bVar7 = (uVar16 | 2) == 3;
                }
                else {
                  bVar7 = (uVar16 | 2) == 2;
                }
                goto LAB_00b34088;
              }
              sVar8 = Tile::GetItemID(this_01);
              if (sVar8 != 0xcd0) {
                if (((uVar16 | 2) == 2) && (sVar8 = Tile::GetItemID(this_01), sVar8 == 0xcd4))
                goto LAB_00b34094;
                if ((lVar24 != 1) || (sVar8 = Tile::GetItemID(this_01), sVar8 != 0xe8c)) {
LAB_00b34084:
                  bVar7 = true;
                  goto LAB_00b34088;
                }
                local_b4._0_2_ = (ushort)(byte)local_b4;
                lVar12 = *(long *)(this + 0x10);
                lVar24 = 2;
                goto LAB_00b33f6c;
              }
              if (uVar16 == 2) {
                if (((byte)this_01[8] >> 5 & 1) != 0) goto LAB_00b34094;
                goto LAB_00b34084;
              }
              if ((uVar16 != 0) || (((byte)this_01[8] >> 5 & 1) != 0)) goto LAB_00b34084;
LAB_00b34094:
              bVar7 = false;
              *(undefined1 *)((long)&local_b4 + lVar24) = 0;
            }
            lVar12 = *(long *)(this + 0x10);
            bVar23 = bVar7 + bVar23;
            lVar24 = lVar24 + 1;
          } while (lVar24 != 4);
          bVar2 = *(byte *)(lVar12 + lVar25 * 0xc + 8);
          local_198 = (ulong)bVar2;
          bVar1 = bVar2 - 2;
          if ((bVar2 + 2 & 0xfc) < 4) {
            bVar1 = bVar2 + 2;
          }
                    /* catch() { ... } // from try @ 00b33db0 with catch @ 00b340d4 */
          uVar16 = (uint)bVar2;
          if (this_00 == (Tile *)0x0) {
LAB_00b34cfc:
                    /* try { // try from 00b34d04 to 00c34d17 has its CatchHandler @ 00b34f2c */
            uVar10 = uVar16;
                    /* try { // try from 00b34d18 to 00c34d27 has its CatchHandler @ 00b34f34 */
                    /* try { // try from 00b34d28 to 00c34f93 has its CatchHandler @ 00b34c30 */
            if (((*(char *)((long)&local_b4 + (ulong)uVar16) == '\0') &&
                (uVar10 = uVar16 + 1 & 3, *(char *)((ulong)&local_b4 | (ulong)uVar10) == '\0')) &&
               (uVar10 = uVar16 + 3 & 3, *(char *)((ulong)&local_b4 | (ulong)uVar10) == '\0')) {
LAB_00b34d74:
              lVar12 = *(long *)(this + 0x10);
              goto LAB_00b34d7c;
            }
            cVar3 = (&DAT_011285ec)[uVar10];
            cVar5 = (&DAT_011285f0)[uVar10];
            piVar17 = (int *)(*(long *)(this + 0x10) + lVar25 * 0xc);
            *(char *)(piVar17 + 2) = (char)uVar10;
            *piVar17 = *piVar17 + (int)cVar3;
            piVar17[1] = piVar17[1] + (int)cVar5;
            cVar3 = *(char *)((long)piVar17 + 9);
            if (cVar3 != '\0') {
              *(char *)((long)piVar17 + 9) = cVar3 + -1;
            }
          }
          else {
                    /* catch() { ... } // from try @ 00b33dc4 with catch @ 00b340dc */
            sVar8 = Tile::GetItemID(this_00);
            if ((sVar8 == 0xcd2) && (*(long *)(this_00 + 0x28) != 0)) {
              uVar16 = *(uint *)(this_00 + 0x3c);
              pBVar11 = (BaseApp *)GetBaseApp();
              BaseApp::GetActiveTimingSystem(pBVar11);
              uVar10 = GetTick();
              if (uVar16 <= uVar10) {
                    /* catch() { ... } // from try @ 00b33dfc with catch @ 00b34120 */
                    /* catch() { ... } // from try @ 00b33e24 with catch @ 00b34128 */
                FUN_010edbf8(&local_c0,"",auStack_c8);
                    /* catch() { ... } // from try @ 00b33e4c with catch @ 00b34130 */
                iVar28 = *(int *)(*(long *)(this_00 + 0x28) + 0xc) % 0x1a;
                iVar26 = 0;
                if (-1 < iVar28) {
                  iVar26 = iVar28;
                }
                    /* catch() { ... } // from try @ 00b33e58 with catch @ 00b34168 */
                switch(*(undefined1 *)(*(long *)(this_00 + 0x28) + 0x30)) {
                case 1:
                  toString<int>(iVar26);
                  plVar14 = (long *)FUN_010f03d0(&local_110,0,"audio/notes/piano_",0x12);
                  local_108 = *plVar14;
                  *plVar14 = (long)&DAT_016128e8;
                  plVar14 = (long *)FUN_010ee814(&local_108,".wav",4);
                  local_100 = *plVar14;
                  *plVar14 = (long)&DAT_016128e8;
                    /* catch() { ... } // from try @ 00b33e9c with catch @ 00b341e4 */
                  FUN_010eec14(&local_c0,&local_100);
                    /* catch() { ... } // from try @ 00b33ea8 with catch @ 00b341ec */
                  if ((undefined8 *)(local_100 + -0x18) != &DAT_016128d0) {
                    piVar17 = (int *)(local_100 + -8);
                    do {
                      iVar26 = *piVar17;
                      cVar3 = '\x01';
                      bVar7 = (bool)ExclusiveMonitorPass(piVar17,0x10);
                      if (bVar7) {
                        *piVar17 = iVar26 + -1;
                        cVar3 = ExclusiveMonitorsStatus();
                      }
                    } while (cVar3 != '\0');
                    if (iVar26 < 1) {
                    /* try { // try from 00b33af4 to 00c33b07 has its CatchHandler @ 00b33c98 */
                      operator_delete((undefined8 *)(local_100 + -0x18));
                    }
                  }
                  if ((undefined8 *)(local_108 + -0x18) != &DAT_016128d0) {
                    piVar17 = (int *)(local_108 + -8);
                    do {
                      iVar26 = *piVar17;
                      cVar3 = '\x01';
                      bVar7 = (bool)ExclusiveMonitorPass(piVar17,0x10);
                      if (bVar7) {
                        *piVar17 = iVar26 + -1;
                        cVar3 = ExclusiveMonitorsStatus();
                      }
                    } while (cVar3 != '\0');
                    /* try { // try from 00b33b18 to 00c33d07 has its CatchHandler @ 00b33a84 */
                    if (iVar26 < 1) {
                      operator_delete((undefined8 *)(local_108 + -0x18));
                    }
                  }
                  puVar15 = (undefined8 *)(local_110 + -0x18);
                  if (puVar15 != &DAT_016128d0) {
                    piVar17 = (int *)(local_110 + -8);
                    do {
                      iVar26 = *piVar17;
                      cVar3 = '\x01';
                      bVar7 = (bool)ExclusiveMonitorPass(piVar17,0x10);
                      if (bVar7) {
                        *piVar17 = iVar26 + -1;
                        cVar3 = ExclusiveMonitorsStatus();
                      }
                    } while (cVar3 != '\0');
LAB_00b347f8:
                    if (iVar26 < 1) {
                      operator_delete(puVar15);
                    }
                  }
                  break;
                case 2:
                  toString<int>(iVar26);
                  plVar14 = (long *)FUN_010f03d0(&local_f8,0,"audio/notes/bass_",0x11);
                  local_f0 = *plVar14;
                  *plVar14 = (long)&DAT_016128e8;
                  plVar14 = (long *)FUN_010ee814(&local_f0,".wav",4);
                  local_e8 = *plVar14;
                  *plVar14 = (long)&DAT_016128e8;
                  FUN_010eec14(&local_c0,&local_e8);
                  if ((undefined8 *)(local_e8 + -0x18) != &DAT_016128d0) {
                    piVar17 = (int *)(local_e8 + -8);
                    /* catch() { ... } // from try @ 00b337dc with catch @ 00b338b4 */
                    do {
                      iVar26 = *piVar17;
                    /* catch() { ... } // from try @ 00b337f0 with catch @ 00b338bc */
                      cVar3 = '\x01';
                      bVar7 = (bool)ExclusiveMonitorPass(piVar17,0x10);
                      if (bVar7) {
                        *piVar17 = iVar26 + -1;
                        cVar3 = ExclusiveMonitorsStatus();
                      }
                    } while (cVar3 != '\0');
                    if (iVar26 < 1) {
                      operator_delete((undefined8 *)(local_e8 + -0x18));
                    }
                  }
                  if ((undefined8 *)(local_f0 + -0x18) != &DAT_016128d0) {
                    piVar17 = (int *)(local_f0 + -8);
                    do {
                      iVar26 = *piVar17;
                      cVar3 = '\x01';
                      bVar7 = (bool)ExclusiveMonitorPass(piVar17,0x10);
                      if (bVar7) {
                        *piVar17 = iVar26 + -1;
                        cVar3 = ExclusiveMonitorsStatus();
                      }
                    } while (cVar3 != '\0');
                    if (iVar26 < 1) {
                      operator_delete((undefined8 *)(local_f0 + -0x18));
                    }
                  }
                  puVar15 = (undefined8 *)(local_f8 + -0x18);
                  if (puVar15 != &DAT_016128d0) {
                    /* try { // try from 00b342f4 to 00c34343 has its CatchHandler @ 00b342f4
                       catch() { ... } // from try @ 00b342f4 with catch @ 00b342f4
                       catch() { ... } // from try @ 00b3437c with catch @ 00b342f4 */
                    piVar17 = (int *)(local_f8 + -8);
                    do {
                      iVar26 = *piVar17;
                      cVar3 = '\x01';
                      bVar7 = (bool)ExclusiveMonitorPass(piVar17,0x10);
                      if (bVar7) {
                        *piVar17 = iVar26 + -1;
                        cVar3 = ExclusiveMonitorsStatus();
                      }
                    } while (cVar3 != '\0');
                    goto LAB_00b347f8;
                  }
                  break;
                case 3:
                  toString<int>(iVar26 % 7);
                    /* try { // try from 00b34344 to 00c3437b has its CatchHandler @ 00b3444c */
                  plVar14 = (long *)FUN_010f03d0(&local_e0,0,"audio/notes/drum_",0x11);
                  local_d8 = *plVar14;
                  *plVar14 = (long)&DAT_016128e8;
                    /* try { // try from 00b3437c to 00c34503 has its CatchHandler @ 00b342f4 */
                  plVar14 = (long *)FUN_010ee814(&local_d8,".wav",4);
                  local_d0 = *plVar14;
                  *plVar14 = (long)&DAT_016128e8;
                  FUN_010eec14(&local_c0,&local_d0);
                  if ((undefined8 *)(local_d0 + -0x18) != &DAT_016128d0) {
                    piVar17 = (int *)(local_d0 + -8);
                    do {
                      iVar26 = *piVar17;
                      cVar3 = '\x01';
                      bVar7 = (bool)ExclusiveMonitorPass(piVar17,0x10);
                      if (bVar7) {
                        *piVar17 = iVar26 + -1;
                        cVar3 = ExclusiveMonitorsStatus();
                      }
                    } while (cVar3 != '\0');
                    if (iVar26 < 1) {
                      operator_delete((undefined8 *)(local_d0 + -0x18));
                    }
                  }
                  if ((undefined8 *)(local_d8 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 00b33924 to 00c3394b has its CatchHandler @ 00b33924
                       catch() { ... } // from try @ 00b33924 with catch @ 00b33924
                       catch() { ... } // from try @ 00b33970 with catch @ 00b33924 */
                    piVar17 = (int *)(local_d8 + -8);
                    do {
                      iVar26 = *piVar17;
                      cVar3 = '\x01';
                      bVar7 = (bool)ExclusiveMonitorPass(piVar17,0x10);
                      if (bVar7) {
                        *piVar17 = iVar26 + -1;
                        cVar3 = ExclusiveMonitorsStatus();
                      }
                    } while (cVar3 != '\0');
                    if (iVar26 < 1) {
                      operator_delete((undefined8 *)(local_d8 + -0x18));
                    }
                  }
                  puVar15 = (undefined8 *)(local_e0 + -0x18);
                  if (puVar15 != &DAT_016128d0) {
                    piVar17 = (int *)(local_e0 + -8);
                    do {
                      iVar26 = *piVar17;
                      cVar3 = '\x01';
                      bVar7 = (bool)ExclusiveMonitorPass(piVar17,0x10);
                      if (bVar7) {
                        *piVar17 = iVar26 + -1;
                        cVar3 = ExclusiveMonitorsStatus();
                      }
                    } while (cVar3 != '\0');
                    goto LAB_00b347f8;
                  }
                  break;
                case 4:
                  toString<int>(iVar26);
                  plVar14 = (long *)FUN_010f03d0(&local_128,0,"audio/notes/sax_",0x10);
                  local_120 = *plVar14;
                  *plVar14 = (long)&DAT_016128e8;
                    /* catch() { ... } // from try @ 00b34344 with catch @ 00b3444c */
                  plVar14 = (long *)FUN_010ee814(&local_120,".wav",4);
                  local_118 = *plVar14;
                  *plVar14 = (long)&DAT_016128e8;
                  FUN_010eec14(&local_c0,&local_118);
                  if ((undefined8 *)(local_118 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 00b3394c to 00c3395f has its CatchHandler @ 00b33a14 */
                    piVar17 = (int *)(local_118 + -8);
                    do {
                      iVar26 = *piVar17;
                    /* try { // try from 00b33960 to 00c3396f has its CatchHandler @ 00b33a1c */
                      cVar3 = '\x01';
                      bVar7 = (bool)ExclusiveMonitorPass(piVar17,0x10);
                      if (bVar7) {
                        *piVar17 = iVar26 + -1;
                        cVar3 = ExclusiveMonitorsStatus();
                      }
                    } while (cVar3 != '\0');
                    if (iVar26 < 1) {
                      operator_delete((undefined8 *)(local_118 + -0x18));
                    }
                  }
                  if ((undefined8 *)(local_120 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 00b33970 to 00c33a83 has its CatchHandler @ 00b33924 */
                    piVar17 = (int *)(local_120 + -8);
                    do {
                      iVar26 = *piVar17;
                      cVar3 = '\x01';
                      bVar7 = (bool)ExclusiveMonitorPass(piVar17,0x10);
                      if (bVar7) {
                        *piVar17 = iVar26 + -1;
                        cVar3 = ExclusiveMonitorsStatus();
                      }
                    } while (cVar3 != '\0');
                    /* catch() { ... } // from try @ 00b33ab0 with catch @ 00b33c54 */
                    if (iVar26 < 1) {
                    /* catch() { ... } // from try @ 00b33ac4 with catch @ 00b33c58 */
                      operator_delete((undefined8 *)(local_120 + -0x18));
                    }
                  }
                  puVar15 = (undefined8 *)(local_128 + -0x18);
                  if (puVar15 != &DAT_016128d0) {
                    piVar17 = (int *)(local_128 + -8);
                    do {
                      iVar26 = *piVar17;
                      cVar3 = '\x01';
                      bVar7 = (bool)ExclusiveMonitorPass(piVar17,0x10);
                      if (bVar7) {
                        *piVar17 = iVar26 + -1;
                        cVar3 = ExclusiveMonitorsStatus();
                      }
                    } while (cVar3 != '\0');
                    goto LAB_00b347f8;
                  }
                  break;
                case 5:
                  toString<int>(iVar26);
                  plVar14 = (long *)FUN_010f03d0(&local_140,0,"audio/notes/flute_",0x12);
                  local_138 = *plVar14;
                    /* try { // try from 00b34504 to 00c345c7 has its CatchHandler @ 00b34504
                       catch() { ... } // from try @ 00b34504 with catch @ 00b34504
                       catch() { ... } // from try @ 00b34634 with catch @ 00b34504 */
                  *plVar14 = (long)&DAT_016128e8;
                  plVar14 = (long *)FUN_010ee814(&local_138,".wav",4);
                  local_130 = *plVar14;
                  *plVar14 = (long)&DAT_016128e8;
                  FUN_010eec14(&local_c0,&local_130);
                  if ((undefined8 *)(local_130 + -0x18) != &DAT_016128d0) {
                    piVar17 = (int *)(local_130 + -8);
                    do {
                      iVar26 = *piVar17;
                      cVar3 = '\x01';
                      bVar7 = (bool)ExclusiveMonitorPass(piVar17,0x10);
                      if (bVar7) {
                        *piVar17 = iVar26 + -1;
                        cVar3 = ExclusiveMonitorsStatus();
                      }
                    } while (cVar3 != '\0');
                    if (iVar26 < 1) {
                    /* catch() { ... } // from try @ 00b33af4 with catch @ 00b33c98 */
                      operator_delete((undefined8 *)(local_130 + -0x18));
                    /* catch() { ... } // from try @ 00b33b08 with catch @ 00b33ca0 */
                    }
                  }
                  if ((undefined8 *)(local_138 + -0x18) != &DAT_016128d0) {
                    piVar17 = (int *)(local_138 + -8);
                    do {
                      iVar26 = *piVar17;
                      cVar3 = '\x01';
                      bVar7 = (bool)ExclusiveMonitorPass(piVar17,0x10);
                      if (bVar7) {
                        *piVar17 = iVar26 + -1;
                        cVar3 = ExclusiveMonitorsStatus();
                      }
                    } while (cVar3 != '\0');
                    if (iVar26 < 1) {
                      operator_delete((undefined8 *)(local_138 + -0x18));
                    }
                  }
                  puVar15 = (undefined8 *)(local_140 + -0x18);
                  if (puVar15 != &DAT_016128d0) {
                    piVar17 = (int *)(local_140 + -8);
                    do {
                      iVar26 = *piVar17;
                      cVar3 = '\x01';
                      bVar7 = (bool)ExclusiveMonitorPass(piVar17,0x10);
                      if (bVar7) {
                        *piVar17 = iVar26 + -1;
                        cVar3 = ExclusiveMonitorsStatus();
                      }
                    } while (cVar3 != '\0');
                    goto LAB_00b347f8;
                  }
                  break;
                case 6:
                  toString<int>(iVar26);
                  plVar14 = (long *)FUN_010f03d0(&local_158,0,"audio/notes/spanish_guitar_",0x1b);
                  local_150 = *plVar14;
                    /* try { // try from 00b345c8 to 00c345db has its CatchHandler @ 00b34850 */
                  *plVar14 = (long)&DAT_016128e8;
                    /* try { // try from 00b345dc to 00c345eb has its CatchHandler @ 00b34858 */
                  plVar14 = (long *)FUN_010ee814(&local_150,".wav",4);
                  local_148 = *plVar14;
                    /* try { // try from 00b345ec to 00c345ff has its CatchHandler @ 00b34860 */
                  *plVar14 = (long)&DAT_016128e8;
                  FUN_010eec14(&local_c0,&local_148);
                    /* try { // try from 00b34600 to 00c3460b has its CatchHandler @ 00b34868 */
                  if ((undefined8 *)(local_148 + -0x18) != &DAT_016128d0) {
                    piVar17 = (int *)(local_148 + -8);
                    do {
                      iVar26 = *piVar17;
                      cVar3 = '\x01';
                      bVar7 = (bool)ExclusiveMonitorPass(piVar17,0x10);
                      if (bVar7) {
                        *piVar17 = iVar26 + -1;
                        cVar3 = ExclusiveMonitorsStatus();
                      }
                    } while (cVar3 != '\0');
                    if (iVar26 < 1) {
                      operator_delete((undefined8 *)(local_148 + -0x18));
                    /* try { // try from 00b33d08 to 00c33daf has its CatchHandler @ 00b33d08
                       catch() { ... } // from try @ 00b33d08 with catch @ 00b33d08
                       catch() { ... } // from try @ 00b33dd4 with catch @ 00b33d08
                       catch() { ... } // from try @ 00b33ed0 with catch @ 00b33d08 */
                    }
                  }
                    /* try { // try from 00b34618 to 00c34633 has its CatchHandler @ 00b34870 */
                  if ((undefined8 *)(local_150 + -0x18) != &DAT_016128d0) {
                    /* catch() { ... } // from try @ 00b3394c with catch @ 00b33a14 */
                    piVar17 = (int *)(local_150 + -8);
                    /* catch() { ... } // from try @ 00b33960 with catch @ 00b33a1c */
                    do {
                      iVar26 = *piVar17;
                      cVar3 = '\x01';
                      bVar7 = (bool)ExclusiveMonitorPass(piVar17,0x10);
                      if (bVar7) {
                        *piVar17 = iVar26 + -1;
                        cVar3 = ExclusiveMonitorsStatus();
                      }
                    } while (cVar3 != '\0');
                    if (iVar26 < 1) {
                      operator_delete((undefined8 *)(local_150 + -0x18));
                    }
                  }
                  puVar15 = (undefined8 *)(local_158 + -0x18);
                    /* try { // try from 00b34634 to 00c3498f has its CatchHandler @ 00b34504 */
                  if (puVar15 != &DAT_016128d0) {
                    piVar17 = (int *)(local_158 + -8);
                    do {
                      iVar26 = *piVar17;
                      cVar3 = '\x01';
                      bVar7 = (bool)ExclusiveMonitorPass(piVar17,0x10);
                      if (bVar7) {
                        *piVar17 = iVar26 + -1;
                        cVar3 = ExclusiveMonitorsStatus();
                      }
                    } while (cVar3 != '\0');
                    goto LAB_00b347f8;
                  }
                  break;
                case 7:
                  toString<int>(iVar26);
                  plVar14 = (long *)FUN_010f03d0(&local_170,0,"audio/notes/violin_",0x13);
                  local_168 = *plVar14;
                  *plVar14 = (long)&DAT_016128e8;
                  plVar14 = (long *)FUN_010ee814(&local_168,".wav",4);
                  local_160 = *plVar14;
                  *plVar14 = (long)&DAT_016128e8;
                  FUN_010eec14(&local_c0,&local_160);
                  if ((undefined8 *)(local_160 + -0x18) != &DAT_016128d0) {
                    piVar17 = (int *)(local_160 + -8);
                    do {
                      iVar26 = *piVar17;
                      cVar3 = '\x01';
                      bVar7 = (bool)ExclusiveMonitorPass(piVar17,0x10);
                      if (bVar7) {
                        *piVar17 = iVar26 + -1;
                        cVar3 = ExclusiveMonitorsStatus();
                      }
                    } while (cVar3 != '\0');
                    if (iVar26 < 1) {
                      operator_delete((undefined8 *)(local_160 + -0x18));
                    }
                  }
                  if ((undefined8 *)(local_168 + -0x18) != &DAT_016128d0) {
                    piVar17 = (int *)(local_168 + -8);
                    do {
                      iVar26 = *piVar17;
                      cVar3 = '\x01';
                      bVar7 = (bool)ExclusiveMonitorPass(piVar17,0x10);
                      if (bVar7) {
                        *piVar17 = iVar26 + -1;
                        cVar3 = ExclusiveMonitorsStatus();
                      }
                    } while (cVar3 != '\0');
                    if (iVar26 < 1) {
                      operator_delete((undefined8 *)(local_168 + -0x18));
                    }
                  }
                  puVar15 = (undefined8 *)(local_170 + -0x18);
                  if (puVar15 != &DAT_016128d0) {
                    piVar17 = (int *)(local_170 + -8);
                    do {
                      iVar26 = *piVar17;
                      cVar3 = '\x01';
                      bVar7 = (bool)ExclusiveMonitorPass(piVar17,0x10);
                      if (bVar7) {
                        *piVar17 = iVar26 + -1;
                        cVar3 = ExclusiveMonitorsStatus();
                      }
                    } while (cVar3 != '\0');
                    goto LAB_00b347f8;
                  }
                  break;
                case 8:
                  toString<int>(iVar26);
                  plVar14 = (long *)FUN_010f03d0(&local_188,0,"audio/notes/lyre_",0x11);
                  local_180 = *plVar14;
                  *plVar14 = (long)&DAT_016128e8;
                  plVar14 = (long *)FUN_010ee814(&local_180,".wav",4);
                  local_178 = *plVar14;
                  *plVar14 = (long)&DAT_016128e8;
                  FUN_010eec14(&local_c0,&local_178);
                  if ((undefined8 *)(local_178 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 00b33a84 to 00c33aaf has its CatchHandler @ 00b33a84
                       catch() { ... } // from try @ 00b33a84 with catch @ 00b33a84
                       catch() { ... } // from try @ 00b33ad4 with catch @ 00b33a84
                       catch() { ... } // from try @ 00b33b18 with catch @ 00b33a84 */
                    piVar17 = (int *)(local_178 + -8);
                    do {
                      iVar26 = *piVar17;
                      cVar3 = '\x01';
                      bVar7 = (bool)ExclusiveMonitorPass(piVar17,0x10);
                      if (bVar7) {
                        *piVar17 = iVar26 + -1;
                        cVar3 = ExclusiveMonitorsStatus();
                      }
                    } while (cVar3 != '\0');
                    if (iVar26 < 1) {
                    /* try { // try from 00b33dc4 to 00c33dd3 has its CatchHandler @ 00b340dc */
                      operator_delete((undefined8 *)(local_178 + -0x18));
                    /* try { // try from 00b33dd4 to 00c33dfb has its CatchHandler @ 00b33d08 */
                    }
                  }
                  if ((undefined8 *)(local_180 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 00b33ab0 to 00c33ac3 has its CatchHandler @ 00b33c54 */
                    piVar17 = (int *)(local_180 + -8);
                    do {
                      iVar26 = *piVar17;
                    /* try { // try from 00b33ac4 to 00c33ad3 has its CatchHandler @ 00b33c58 */
                      cVar3 = '\x01';
                      bVar7 = (bool)ExclusiveMonitorPass(piVar17,0x10);
                      if (bVar7) {
                        *piVar17 = iVar26 + -1;
                        cVar3 = ExclusiveMonitorsStatus();
                      }
                    } while (cVar3 != '\0');
                    if (iVar26 < 1) {
                    /* try { // try from 00b33dfc to 00c33e13 has its CatchHandler @ 00b34120 */
                      operator_delete((undefined8 *)(local_180 + -0x18));
                    }
                  }
                  puVar15 = (undefined8 *)(local_188 + -0x18);
                  if (puVar15 != &DAT_016128d0) {
                    piVar17 = (int *)(local_188 + -8);
                    do {
                      iVar26 = *piVar17;
                      cVar3 = '\x01';
                      bVar7 = (bool)ExclusiveMonitorPass(piVar17,0x10);
                      if (bVar7) {
                        *piVar17 = iVar26 + -1;
                        cVar3 = ExclusiveMonitorsStatus();
                      }
                    } while (cVar3 != '\0');
                    goto LAB_00b347f8;
                  }
                }
                if ((*(long *)(local_c0 + -0x18) != 0) && (lVar12 = GetGameLogic(), lVar12 != 0)) {
                  uVar27 = GetGameLogic();
                  FUN_010f1568(&local_190,&local_c0);
                  GameLogicComponent::PlaySoundAsMusic
                            ((GameLogicComponent *)0x3f800000,uVar27,&local_190);
                    /* catch() { ... } // from try @ 00b345c8 with catch @ 00b34850 */
                    /* catch() { ... } // from try @ 00b345dc with catch @ 00b34858 */
                  if ((undefined8 *)(local_190 + -0x18) != &DAT_016128d0) {
                    piVar17 = (int *)(local_190 + -8);
                    do {
                      iVar26 = *piVar17;
                      cVar3 = '\x01';
                      bVar7 = (bool)ExclusiveMonitorPass(piVar17,0x10);
                      if (bVar7) {
                        *piVar17 = iVar26 + -1;
                        cVar3 = ExclusiveMonitorsStatus();
                      }
                    } while (cVar3 != '\0');
                    if (iVar26 < 1) {
                      operator_delete((undefined8 *)(local_190 + -0x18));
                    }
                  }
                }
                lVar12 = GetItemInfoManager();
                    /* catch() { ... } // from try @ 00b345ec with catch @ 00b34860 */
                    /* catch() { ... } // from try @ 00b34600 with catch @ 00b34868 */
                    /* catch() { ... } // from try @ 00b34618 with catch @ 00b34870 */
                Tile::SetEffectTimer
                          (this_00,*(int *)(*(long *)(lVar12 + 8) +
                                            (ulong)*(ushort *)(this_00 + 4) * 0x198 + 0xc4));
                if ((undefined8 *)(local_c0 + -0x18) != &DAT_016128d0) {
                  piVar17 = (int *)(local_c0 + -8);
                  do {
                    /* try { // try from 00b337dc to 00c337ef has its CatchHandler @ 00b338b4 */
                    iVar26 = *piVar17;
                    cVar3 = '\x01';
                    bVar7 = (bool)ExclusiveMonitorPass(piVar17,0x10);
                    if (bVar7) {
                      *piVar17 = iVar26 + -1;
                      cVar3 = ExclusiveMonitorsStatus();
                    }
                  } while (cVar3 != '\0');
                    /* try { // try from 00b33800 to 00c33923 has its CatchHandler @ 00b337b4 */
                  if (iVar26 < 1) {
                    operator_delete((undefined8 *)(local_c0 + -0x18));
                  }
                }
              }
            }
            sVar8 = Tile::GetItemID(this_00);
            if (sVar8 == 0xeba) {
              *(undefined1 *)(*(long *)(this + 0x10) + lVar25 * 0xc + 9) = 0;
            }
            sVar8 = Tile::GetItemID(this_00);
            if (sVar8 == 0xebc) {
              *(undefined1 *)(*(long *)(this + 0x10) + lVar25 * 0xc + 9) = 0;
            }
            sVar8 = Tile::GetItemID(this_00);
            if (((sVar8 == 0xcd6) || (sVar8 = Tile::GetItemID(this_00), sVar8 == 0xdaa)) ||
               (sVar8 = Tile::GetItemID(this_00), sVar8 == 0xe8c)) goto LAB_00b34d74;
            sVar8 = Tile::GetItemID(this_00);
            if (sVar8 == 0xeb6) {
              cVar3 = *(char *)(*(long *)(this + 0x10) + lVar25 * 0xc + 8);
              if (((byte)this_00[8] >> 5 & 1) == 0) {
                if (cVar3 == '\0') {
                  local_198 = 1;
                }
                else if (cVar3 == '\x01') {
                  local_198 = 0;
                }
                else {
                  uVar16 = 2;
                  if (cVar3 == '\x02') {
                    uVar16 = 3;
                  }
                  local_198 = (ulong)uVar16;
                }
              }
              else if (cVar3 == '\0') {
                local_198 = 3;
              }
              else if (cVar3 == '\x01') {
                local_198 = 2;
              }
              else {
                    /* try { // try from 00b34990 to 00c349fb has its CatchHandler @ 00b34990
                       catch() { ... } // from try @ 00b34990 with catch @ 00b34990
                       catch() { ... } // from try @ 00b34a08 with catch @ 00b34990
                       catch() { ... } // from try @ 00b34abc with catch @ 00b34990 */
                local_198 = (ulong)(cVar3 == '\x02');
              }
              local_b4 = 0;
              *(undefined1 *)((long)&local_b4 + local_198) =
                   *(undefined1 *)((long)&local_b4 + local_198);
            }
            sVar8 = Tile::GetItemID(this_00);
            if (sVar8 == 0xeb8) {
              if (((byte)this_00[8] >> 6 & 1) == 0) {
                local_b4._0_3_ = (uint3)(ushort)local_b4;
                local_b4 = local_b4 & 0xffffff00;
              }
              else {
                local_b4 = local_b4 & 0xffffff;
                local_b4._0_2_ = (ushort)(byte)local_b4;
              }
            }
            sVar8 = Tile::GetItemID(this_00);
            if (sVar8 == 0xea8) {
                    /* try { // try from 00b349fc to 00c34a07 has its CatchHandler @ 00b34bc0 */
              if (((byte)this_00[8] >> 5 & 1) == 0) {
                    /* try { // try from 00b34a08 to 00c34a33 has its CatchHandler @ 00b34990 */
                local_198._0_4_ = 0;
                local_b4 = local_b4 & 0xff;
              }
              else {
                local_b4 = local_b4 & 0xff0000;
                local_198._0_4_ = 2;
              }
            }
            sVar8 = Tile::GetItemID(this_00);
            if (sVar8 == 0xeaa) {
                    /* try { // try from 00b34a34 to 00c34a47 has its CatchHandler @ 00b34c14 */
              local_b4 = local_b4 & 0xff000000;
              local_198._0_4_ = 3;
            }
            sVar8 = Tile::GetItemID(this_00);
                    /* try { // try from 00b34a4c to 00c34abb has its CatchHandler @ 00b34b88 */
            if (sVar8 == 0xeac) {
              local_b4 = (local_b4 >> 8 & 0xff) << 8;
              local_198._0_4_ = 1;
            }
            sVar8 = Tile::GetItemID(this_00);
            if (sVar8 == 0xcd0) {
              if (((byte)this_00[8] >> 6 & 1) != 0) {
                Tile::RemoveFlag(this_00,0x40);
                if (((byte)this_00[8] >> 5 & 1) == 0) {
                  local_b4._0_3_ = (uint3)(ushort)local_b4;
                }
                else {
                  local_b4 = local_b4 & 0xffffff00;
                }
                    /* try { // try from 00b34abc to 00c34c2f has its CatchHandler @ 00b34990 */
                if (((*(byte *)(*(long *)(this + 0x10) + lVar25 * 0xc + 8) | 2) == 3) &&
                   (((local_b4 | local_b4 >> 0x10) & 0xff) != 0)) {
                  local_198._0_4_ = (uint)((byte)local_b4 == '\0') << 1;
                }
                Tile::ToggleFlag(this_00,0x20);
                Tile::SetEffectTimer(this_00,0);
                Tile::DidEffectJustEnd(this_00);
                goto LAB_00b34b08;
              }
LAB_00b34b24:
              *(undefined1 *)(*(long *)(this + 0x10) + lVar25 * 0xc + 10) = 0x1e;
            }
            else {
LAB_00b34b08:
              sVar8 = Tile::GetItemID(this_00);
              if (sVar8 == 0xd56) {
                uVar4 = *(ushort *)(this_00 + 8);
                if ((uVar4 >> 6 & 1) == 0) goto LAB_00b34b24;
                local_198._0_4_ = uVar4 >> 9 & 1 | (uVar4 >> 5 & 1) << 1;
                Tile::RemoveFlag(this_00,0x40);
              }
              sVar8 = Tile::GetItemID(this_00);
              uVar16 = (uint)local_198;
              if (sVar8 != 0xd54) goto LAB_00b34cfc;
              lVar12 = 0;
              *(undefined1 *)(*(long *)(this + 0x10) + lVar25 * 0xc + 10) = 200;
              lVar24 = *(long *)(this + 0x10);
              iVar26 = 0;
              do {
                    /* catch() { ... } // from try @ 00b34a4c with catch @ 00b34b88 */
                if (((*(char *)(lVar24 + lVar12 + 9) != '\0') &&
                    (*(uint *)(lVar24 + lVar12) == (*(ushort *)(this_00 + 10) & 0xff))) &&
                   ((*(uint *)(lVar24 + lVar12 + 4) == (uint)(*(ushort *)(this_00 + 10) >> 8) &&
                    (*(char *)(lVar24 + lVar12 + 10) != '\0')))) {
                  iVar26 = iVar26 + 1;
                }
                    /* catch() { ... } // from try @ 00b349fc with catch @ 00b34bc0 */
                lVar12 = lVar12 + 0xc;
              } while (lVar12 != 600);
              if (((int)((*(byte *)((long)&local_b4 + (ulong)bVar1) ^ 1) + (uint)bVar23) <=
                   iVar26 + 1) && (uVar4 = *(ushort *)(this_00 + 8), (uVar4 >> 6 & 1) != 0)) {
                Tile::RemoveFlag(this_00,0x40);
                lVar24 = *(long *)(this + 0x10);
                    /* catch() { ... } // from try @ 00b34a34 with catch @ 00b34c14 */
                lVar12 = 0;
                iVar26 = 0;
                do {
                  pcVar18 = (char *)(lVar24 + lVar12 * 0xc + 9);
                  cVar3 = *pcVar18;
                  if (cVar3 != '\0') {
                    puVar20 = (uint *)(lVar24 + lVar12 * 0xc);
                    /* try { // try from 00b34c30 to 00c34c9f has its CatchHandler @ 00b34c30
                       catch() { ... } // from try @ 00b34c30 with catch @ 00b34c30
                       catch() { ... } // from try @ 00b34cac with catch @ 00b34c30
                       catch() { ... } // from try @ 00b34d28 with catch @ 00b34c30 */
                    uVar16 = *puVar20;
                    if (uVar16 == (*(ushort *)(this_00 + 10) & 0xff)) {
                      puVar21 = (uint *)(lVar24 + lVar12 * 0xc + 4);
                      uVar10 = *puVar21;
                      if (uVar10 == *(ushort *)(this_00 + 10) >> 8) {
                        pbVar22 = (byte *)(lVar24 + lVar12 * 0xc + 10);
                        if (*pbVar22 != 0) {
                          if (iVar26 < 4) {
                            lVar19 = (long)iVar26 + -1;
                            do {
                              if (((int)lVar19 - (uVar4 >> 9 & 1 | (uVar4 >> 5 & 1) << 1) != -1) &&
                                 (*(char *)((long)&local_b4 + lVar19 + 1) != '\0')) break;
                              lVar19 = lVar19 + 1;
                            } while (lVar19 < 3);
                            iVar26 = (int)lVar19 + 1;
                            if (iVar26 < 4) {
                    /* try { // try from 00b34ca0 to 00c34cab has its CatchHandler @ 00b34eac */
                              *pbVar22 = 0;
                              cVar5 = (&DAT_011285ec)[iVar26];
                    /* try { // try from 00b34cac to 00c34ccf has its CatchHandler @ 00b34c30 */
                              cVar6 = (&DAT_011285f0)[iVar26];
                              *(char *)(lVar24 + lVar12 * 0xc + 8) = (char)iVar26;
                              *puVar20 = uVar16 + (int)cVar5;
                              *puVar21 = uVar10 + (int)cVar6;
                    /* try { // try from 00b34cd0 to 00c34ce3 has its CatchHandler @ 00b34eec */
                              *pcVar18 = cVar3 + -1;
                              iVar26 = (int)lVar19 + 2;
                              goto LAB_00b34cec;
                            }
                          }
                          if (0x1e < *pbVar22) {
                    /* try { // try from 00b34ce4 to 00c34cf3 has its CatchHandler @ 00b34ef4 */
                            *pbVar22 = 0x1e;
                          }
                        }
                      }
                    }
                  }
LAB_00b34cec:
                  lVar12 = lVar12 + 1;
                } while (lVar12 != 0x32);
              }
            }
          }
        }
        else {
          if (this_00 != (Tile *)0x0) {
            if (((byte)this_00[8] >> 2 & 1) != 0) {
              *pcVar18 = '\0';
              *(undefined1 *)(lVar12 + lVar25 * 0xc + 9) = 0;
              Tile::RemoveFlag(this_00,4);
              goto LAB_00b34d84;
            }
            sVar8 = Tile::GetItemID(this_00);
                    /* try { // try from 00b33ec0 to 00c33ecf has its CatchHandler @ 00b3408c */
                    /* try { // try from 00b33ed0 to 00c342f3 has its CatchHandler @ 00b33d08 */
            if ((((sVar8 == 0xcd0) || (sVar8 = Tile::GetItemID(this_00), sVar8 == 0xd56)) ||
                (sVar8 = Tile::GetItemID(this_00), sVar8 == 0xd54)) &&
               (((byte)this_00[8] >> 6 & 1) != 0)) {
              lVar12 = *(long *)(this + 0x10);
              lVar24 = 0;
              bVar23 = 0;
              *(undefined1 *)(lVar12 + lVar25 * 0xc + 10) = 0;
              goto LAB_00b33f6c;
            }
          }
          lVar12 = *(long *)(this + 0x10);
          lVar24 = lVar12 + lVar25 * 0xc;
          cVar3 = *(char *)(lVar24 + 10) + -1;
          *(char *)(lVar24 + 10) = cVar3;
          if (cVar3 != '\0') goto LAB_00b34d84;
LAB_00b34d7c:
          *(undefined1 *)(lVar12 + lVar25 * 0xc + 9) = 0;
        }
LAB_00b34d84:
        lVar25 = lVar25 + 1;
      } while (lVar25 < 0x32);
      iVar26 = *(int *)(this + 8);
    } while (100 < (uint)(iVar9 - iVar26));
  }
  if (___stack_chk_guard != local_a8) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
  return;
}
