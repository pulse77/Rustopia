
/* WARNING: Removing unreachable block (ram,0x01178728) */
/* WARNING: Removing unreachable block (ram,0x01178640) */
/* WARNING: Removing unreachable block (ram,0x011788d8) */
/* WARNING: Removing unreachable block (ram,0x01178620) */
/* WARNING: Removing unreachable block (ram,0x0117876c) */
/* WARNING: Removing unreachable block (ram,0x01178858) */
/* WARNING: Removing unreachable block (ram,0x01178898) */
/* WARNING: Removing unreachable block (ram,0x0117883c) */
/* WARNING: Removing unreachable block (ram,0x01178878) */
/* WARNING: Removing unreachable block (ram,0x011788b8) */
/* WARNING: Removing unreachable block (ram,0x011785dc) */
/* WARNING: Removing unreachable block (ram,0x011785b4) */
/* WARNING: Removing unreachable block (ram,0x0117891c) */
/* WARNING: Removing unreachable block (ram,0x0117881c) */
/* WARNING: Removing unreachable block (ram,0x01178660) */
/* WARNING: Removing unreachable block (ram,0x01178708) */
/* NetAvatar::DrawPlayerNameLabel() */

void __thiscall NetAvatar::DrawPlayerNameLabel(NetAvatar *this)

{
  PlayerAdventure *this_00;
  NetAvatar *pNVar1;
  uint uVar2;
  short sVar3;
  short sVar4;
  ushort uVar5;
  char cVar6;
  long lVar7;
  bool bVar8;
  bool bVar9;
  byte bVar10;
  short sVar11;
  ushort uVar12;
  uint uVar13;
  int iVar14;
  uint uVar15;
  App *pAVar16;
  long lVar17;
  GameLogicComponent *pGVar18;
  ulong uVar19;
  undefined8 uVar20;
  BaseApp *this_01;
  ulong *puVar21;
  long *plVar22;
  ResourceManager *pRVar23;
  undefined8 *puVar24;
  long lVar25;
  long lVar26;
  long lVar27;
  long lVar28;
  TileSheetManager *pTVar29;
  Tile *this_02;
  Surface *pSVar30;
  ItemInfoManager *pIVar31;
  ItemInfo *pIVar32;
  ItemInfo *pIVar33;
  SurfaceAnim *pSVar34;
  int iVar35;
  int *piVar36;
  short sVar37;
  SurfaceAnim *pSVar38;
  TileExtra *this_03;
  long *plVar39;
  long *plVar40;
  float fVar41;
  float fVar42;
  undefined8 uVar43;
  float fVar44;
  undefined4 uVar45;
  float fVar46;
  undefined4 uVar47;
  float fVar48;
  float fVar49;
  float fVar50;
  undefined8 *in_stack_fffffffffffffda0;
  uint7 uVar51;
  ulong in_stack_fffffffffffffda8;
  uint in_stack_fffffffffffffdb0;
  float *local_230;
  undefined8 local_220;
  undefined8 local_218;
  undefined8 local_210;
  float local_208;
  float fStack_204;
  float local_200;
  float fStack_1fc;
  float local_1f8;
  float fStack_1f4;
  undefined4 local_1f0;
  float fStack_1ec;
  undefined4 local_1e8;
  float fStack_1e4;
  undefined8 local_1e0;
  undefined8 local_1d8;
  undefined8 local_1d0;
  undefined8 local_1c8;
  long local_1c0;
  float local_1b8;
  float fStack_1b4;
  undefined8 local_1b0;
  undefined8 local_1a8;
  undefined8 local_1a0;
  undefined8 local_198;
  long local_190;
  undefined8 local_188;
  float local_180;
  float fStack_17c;
  undefined8 local_178;
  float local_170;
  float fStack_16c;
  long local_168;
  undefined8 local_160;
  float local_158;
  float local_154;
  undefined8 local_150;
  undefined8 local_148;
  undefined4 local_140;
  undefined4 local_13c;
  undefined8 local_138;
  undefined4 local_130;
  undefined4 local_12c;
  float local_128;
  float local_124;
  int local_120;
  undefined4 uStack_11c;
  undefined8 local_118;
  undefined8 local_110;
  CL_Vec2<float> aCStack_108 [8];
  undefined8 local_100;
  undefined8 uStack_f8;
  undefined8 local_f0;
  undefined8 local_e8;
  float local_e0;
  float fStack_dc;
  float local_d8;
  float local_d4;
  float local_d0;
  float fStack_cc;
  undefined8 local_c8;
  float local_c0;
  float local_bc;
  float local_b8;
  float fStack_b4;
  float local_b0;
  float local_ac;
  long local_a8;
  
  lVar7 = tpidr_el0;
  local_a8 = *(long *)(lVar7 + 0x28);
  if (*(long *)(this + 0xe8) == 0) {
    pAVar16 = (App *)GetApp();
                    /* try { // try from 011762f4 to 0127632b has its CatchHandler @ 011762f4
                       catch() { ... } // from try @ 011762f4 with catch @ 011762f4
                       catch() { ... } // from try @ 01176334 with catch @ 011762f4
                       catch() { ... } // from try @ 011763f8 with catch @ 011762f4
                       catch() { ... } // from try @ 01176528 with catch @ 011762f4 */
    bVar10 = App::GetClientSettingBit(pAVar16,0x80);
    this[0x2cf9] = (NetAvatar)(~bVar10 & 1);
    if (*(long *)(this + 0xe8) != 0) goto LAB_01176310;
  }
  else {
LAB_01176310:
    lVar17 = GetGameLogic();
    if ((*(long *)(lVar17 + 0xf0) != 0) &&
       (lVar17 = GetGameLogic(), *(long *)(*(long *)(lVar17 + 0xf0) + 0x180) != 0)) {
                    /* try { // try from 0117632c to 01276333 has its CatchHandler @ 01176728 */
      lVar17 = GetGameLogic();
                    /* try { // try from 01176334 to 01276353 has its CatchHandler @ 011762f4 */
      sVar11 = Tile::GetItemID(*(Tile **)(*(long *)(lVar17 + 0xf0) + 0x180));
      if (sVar11 == 0x12c2) {
        pGVar18 = (GameLogicComponent *)GetGameLogic();
        lVar17 = GameLogicComponent::GetLocalPlayer(pGVar18);
                    /* try { // try from 01176354 to 01276367 has its CatchHandler @ 01176724 */
                    /* try { // try from 01176368 to 01276377 has its CatchHandler @ 0117671c */
        if ((lVar17 != 0) &&
           (lVar17 = GetGameLogic(),
           *(long *)(*(long *)(*(long *)(lVar17 + 0xf0) + 0x180) + 0x28) != 0)) {
          lVar17 = GetGameLogic();
                    /* try { // try from 01176378 to 0127638b has its CatchHandler @ 01176714 */
          this_03 = *(TileExtra **)(*(long *)(*(long *)(lVar17 + 0xf0) + 0x180) + 0x28);
          pGVar18 = (GameLogicComponent *)GetGameLogic();
          lVar17 = GameLogicComponent::GetLocalPlayer(pGVar18);
                    /* try { // try from 01176390 to 012763f7 has its CatchHandler @ 0117687c */
          uVar19 = TileExtra::HasKeyToLock(this_03,*(int *)(lVar17 + 0x104),(Tile *)0x0,true);
          if ((uVar19 & 1) != 0) {
            NetMoving::GetCollisionRectScreen();
            GetCamera();
            WorldCamera::GetViewScreenRect();
            if ((((local_b0 <= (float)local_c8) || (local_c0 <= local_b8)) ||
                (local_ac <= local_c8._4_4_)) || (local_bc <= fStack_b4)) {
                    /* try { // try from 01176420 to 01276433 has its CatchHandler @ 01176710 */
              local_c8 = CONCAT44((fStack_b4 + local_ac) * 0.5,(local_b0 + local_b8) * 0.5);
              CL_Vec2<float>::CL_Vec2((CL_Vec2<float> *)&local_d0,(CL_Pointx *)&local_c8);
              GetCamera();
              WorldCamera::GetViewScreenRect();
                    /* try { // try from 01176434 to 01276443 has its CatchHandler @ 01176708 */
                    /* try { // try from 01176444 to 01276457 has its CatchHandler @ 01176700 */
                    /* try { // try from 01176458 to 012764bf has its CatchHandler @ 011767ec */
              if (((local_d0 <= local_e0) || (local_d8 <= local_d0)) ||
                 ((fStack_cc <= fStack_dc || (local_d4 <= fStack_cc)))) {
                fVar49 = (local_e0 + local_d8) * 0.5;
                fVar46 = (fStack_dc + local_d4) * 0.5;
                fVar44 = (fVar46 - fStack_cc) / (fVar49 - local_d0);
                    /* try { // try from 011764f8 to 01276527 has its CatchHandler @ 0117678c */
                    /* try { // try from 01176528 to 01276937 has its CatchHandler @ 011762f4 */
                if (((((fVar49 < local_d0) ||
                      (fVar41 = fStack_cc + (local_e0 - local_d0) * fVar44, fVar41 < fStack_dc)) ||
                     (fVar42 = local_e0, local_d4 < fVar41)) &&
                    ((((local_d0 < fVar49 ||
                       (fVar41 = fStack_cc + (local_d8 - local_d0) * fVar44, fVar41 < fStack_dc)) ||
                      (fVar42 = local_d8, local_d4 < fVar41)) &&
                     (((fVar46 < fStack_cc ||
                       (fVar42 = local_d0 + (fStack_dc - fStack_cc) / fVar44, fVar42 < local_e0)) ||
                      (fVar41 = fStack_dc, local_d8 < fVar42)))))) &&
                   (((fStack_cc < fVar46 ||
                     (fVar42 = local_d0 + (local_d4 - fStack_cc) / fVar44, fVar42 < local_e0)) ||
                    (fVar41 = local_d4, local_d8 < fVar42)))) goto LAB_01176530;
              }
              else {
LAB_01176530:
                fVar42 = local_d0;
                fVar41 = fStack_cc;
              }
              GetCamera();
              WorldCamera::GetViewScreenRect();
              local_e8 = CONCAT44(((float)((ulong)local_c8 >> 0x20) + local_bc) * 0.5,
                                  ((float)local_c8 + local_c0) * 0.5);
              local_f0 = (undefined1 *)
                         CONCAT44((fStack_b4 + local_ac) * 0.5,(local_b8 + local_b0) * 0.5);
              uVar43 = AngleBetweenPointsInDegrees((CL_Vec2 *)&local_e8,(CL_Vec2 *)&local_f0);
              fVar46 = ((float)uVar43 * 3.1415927) / 180.0;
              fVar44 = cosf(fVar46);
              fVar46 = sinf(fVar46);
              lVar17 = GetWorldRenderer();
              uVar20 = ParticleSystem::GetImageSurface((ParticleSystem *)(lVar17 + 0xf8));
              lVar17 = GetCamera();
              uStack_f8 = *(undefined8 *)(lVar17 + 0x28);
              local_100 = 0;
              in_stack_fffffffffffffdb0 = 0;
              in_stack_fffffffffffffda8 = 0;
              in_stack_fffffffffffffda0 =
                   (undefined8 *)((ulong)in_stack_fffffffffffffda0 & 0xffffffffffffff00);
              SurfaceAnim::BlitRotatedAnim
                        (fVar42 + fVar44 * 16.0,fVar41 + fVar46 * 16.0,uVar43,uVar20,0xe,0xb,
                         &uStack_f8,1,0xffffffff,&local_100,0,in_stack_fffffffffffffda0,0,0);
            }
          }
        }
      }
    }
  }
  if (((byte)this[0x13a] >> 4 & 1) != 0) {
    lVar17 = GetWorldRenderer();
    lVar17 = ParticleSystem::GetImageSurface((ParticleSystem *)(lVar17 + 0xf8));
    *(undefined4 *)(lVar17 + 0x34) = 1;
    uVar20 = GetCamera();
    NetMoving::GetCollisionRectWorld();
    local_c8 = CONCAT44((fStack_b4 + local_ac) * 0.5,(local_b8 + local_b0) * 0.5);
    CL_Vec2<float>::CL_Vec2(aCStack_108,(CL_Pointx *)&local_c8);
    local_110 = NEON_fmov(0x40400000,4);
    this_01 = (BaseApp *)GetBaseApp();
    BaseApp::GetActiveTimingSystem(this_01);
    uVar13 = GetTick();
    in_stack_fffffffffffffda0 = &local_118;
    local_118 = 0;
    WorldCamera::RenderWithCameraAnim
              ((WorldCamera *)(((float)(uVar13 % 10000) * 360.0) / 5000.0),uVar20,lVar17,4,7,
               aCStack_108,&local_110,1,0xffffff64,in_stack_fffffffffffffda0,
               in_stack_fffffffffffffda8 & 0xffffffffffffff00,in_stack_fffffffffffffdb0 & 0xffffff00
               ,0);
    *(undefined4 *)(lVar17 + 0x34) = 2;
  }
                    /* catch() { ... } // from try @ 011764e0 with catch @ 011766fc */
                    /* catch() { ... } // from try @ 01176444 with catch @ 01176700 */
  FUN_01c0eb7c(&local_b8,this + 0x28);
                    /* catch() { ... } // from try @ 01176434 with catch @ 01176708 */
                    /* catch() { ... } // from try @ 01176420 with catch @ 01176710 */
  if (*(short *)(this + 0x224) == 0x10a4) {
                    /* catch() { ... } // from try @ 01176378 with catch @ 01176714 */
                    /* catch() { ... } // from try @ 01176368 with catch @ 0117671c */
                    /* catch() { ... } // from try @ 01176354 with catch @ 01176724 */
    FUN_01c0d7e0(&local_b8,"`9*Present Goblin*``",0x14);
  }
                    /* catch() { ... } // from try @ 0117632c with catch @ 01176728 */
  if (((*(long *)(this + 0xe8) == 0) && (this[0x27b] != (NetAvatar)0x0)) &&
     (0 < *(int *)(this + 0x280))) {
    if (*(int *)(this + 0x280) == 1) {
      FUN_01c0eb7c(&local_c8,&local_b8);
      FUN_01c0be28(&local_c8," `4(last life!)``",0x11);
                    /* catch() { ... } // from try @ 01176458 with catch @ 011767ec */
      FUN_01c0c228(&local_b8,&local_c8);
      puVar24 = (undefined8 *)(local_c8 + -0x18);
      if (puVar24 != &DAT_025c2b50) {
        piVar36 = (int *)(local_c8 + -8);
        do {
          iVar14 = *piVar36;
          cVar6 = '\x01';
          bVar8 = (bool)ExclusiveMonitorPass(piVar36,0x10);
          if (bVar8) {
            *piVar36 = iVar14 + -1;
            cVar6 = ExclusiveMonitorsStatus();
          }
        } while (cVar6 != '\0');
joined_r0x01178868:
        if (iVar14 < 1) {
          operator_delete(puVar24);
        }
      }
    }
    else {
                    /* catch() { ... } // from try @ 01176f70 with catch @ 0117726c */
      FUN_01c0eb7c(&local_f0,&local_b8);
      FUN_01c0be28(&local_f0,&DAT_01c48e9f,4);
      toString<int>(*(int *)(this + 0x280));
                    /* catch() { ... } // from try @ 01177010 with catch @ 011772a4 */
                    /* catch() { ... } // from try @ 01176ee0 with catch @ 011772a8 */
      uVar19 = *(long *)(CONCAT44(uStack_11c,local_120) + -0x18) + *(long *)(local_f0 + -0x18);
                    /* catch() { ... } // from try @ 01176e6c with catch @ 011772ac */
                    /* catch() { ... } // from try @ 01176e4c with catch @ 011772b0 */
      if ((*(ulong *)(local_f0 + -0x10) < uVar19) &&
         (uVar19 <= *(ulong *)(CONCAT44(uStack_11c,local_120) + -0x10))) {
                    /* try { // try from 011774dc to 0127786f has its CatchHandler @ 011773c8 */
        puVar21 = (ulong *)FUN_01c0d9e4(&local_120,0);
      }
      else {
        puVar21 = (ulong *)FUN_01c0bc68(&local_f0,&local_120);
      }
      local_e8 = *puVar21;
      *puVar21 = (ulong)&DAT_025c2b68;
      plVar39 = (long *)FUN_01c0be28(&local_e8," lives)``",9);
      local_c8 = *plVar39;
      *plVar39 = (long)&DAT_025c2b68;
      FUN_01c0c228(&local_b8,&local_c8);
      if ((undefined8 *)(local_c8 + -0x18) != &DAT_025c2b50) {
        piVar36 = (int *)(local_c8 + -8);
        do {
          iVar14 = *piVar36;
          cVar6 = '\x01';
          bVar8 = (bool)ExclusiveMonitorPass(piVar36,0x10);
          if (bVar8) {
            *piVar36 = iVar14 + -1;
            cVar6 = ExclusiveMonitorsStatus();
          }
        } while (cVar6 != '\0');
        if (iVar14 < 1) {
                    /* catch() { ... } // from try @ 01177f88 with catch @ 0117888c */
          operator_delete((undefined8 *)(local_c8 + -0x18));
        }
      }
      if ((undefined8 *)(local_e8 - 0x18) != &DAT_025c2b50) {
        piVar36 = (int *)(local_e8 - 8);
        do {
          iVar14 = *piVar36;
          cVar6 = '\x01';
          bVar8 = (bool)ExclusiveMonitorPass(piVar36,0x10);
          if (bVar8) {
            *piVar36 = iVar14 + -1;
            cVar6 = ExclusiveMonitorsStatus();
          }
        } while (cVar6 != '\0');
        if (iVar14 < 1) {
          operator_delete((undefined8 *)(local_e8 - 0x18));
                    /* try { // try from 011788b4 to 012788c7 has its CatchHandler @ 011789c0 */
        }
      }
      puVar24 = (undefined8 *)(CONCAT44(uStack_11c,local_120) + -0x18);
      if (puVar24 != &DAT_025c2b50) {
        piVar36 = (int *)(CONCAT44(uStack_11c,local_120) + -8);
                    /* catch() { ... } // from try @ 01177ff0 with catch @ 011787e0 */
        do {
          iVar14 = *piVar36;
          cVar6 = '\x01';
          bVar8 = (bool)ExclusiveMonitorPass(piVar36,0x10);
          if (bVar8) {
            *piVar36 = iVar14 + -1;
            cVar6 = ExclusiveMonitorsStatus();
          }
        } while (cVar6 != '\0');
                    /* try { // try from 011788c8 to 012788cf has its CatchHandler @ 01178950 */
        if (iVar14 < 1) {
                    /* try { // try from 011788d0 to 012789c3 has its CatchHandler @ 01178898 */
          operator_delete(puVar24);
        }
      }
      puVar24 = (undefined8 *)(local_f0 + -0x18);
      if (puVar24 != &DAT_025c2b50) {
        piVar36 = (int *)(local_f0 + -8);
        do {
          iVar14 = *piVar36;
          cVar6 = '\x01';
          bVar8 = (bool)ExclusiveMonitorPass(piVar36,0x10);
          if (bVar8) {
            *piVar36 = iVar14 + -1;
            cVar6 = ExclusiveMonitorsStatus();
          }
        } while (cVar6 != '\0');
        goto joined_r0x01178868;
      }
    }
  }
  lVar17 = CONCAT44(fStack_b4,local_b8);
  puVar21 = (ulong *)(lVar17 + -0x18);
  uVar19 = *puVar21;
  if (uVar19 < 5) goto LAB_01178694;
  if (uVar19 < 0xc) {
    bVar8 = false;
  }
  else {
    FUN_01c0add8(&local_c8,&local_b8,uVar19 - 0xc,0xffffffffffffffff);
    iVar14 = FUN_01c0d034(&local_c8," of Legend``");
    bVar8 = iVar14 == 0;
    if ((undefined8 *)(local_c8 + -0x18) != &DAT_025c2b50) {
                    /* catch() { ... } // from try @ 011764f8 with catch @ 0117678c */
      piVar36 = (int *)(local_c8 + -8);
      do {
        iVar14 = *piVar36;
        cVar6 = '\x01';
        bVar9 = (bool)ExclusiveMonitorPass(piVar36,0x10);
        if (bVar9) {
          *piVar36 = iVar14 + -1;
          cVar6 = ExclusiveMonitorsStatus();
        }
      } while (cVar6 != '\0');
      if (iVar14 < 1) {
        operator_delete((undefined8 *)(local_c8 + -0x18));
      }
    }
  }
  uVar19 = IsTabletSize();
  if ((uVar19 & 1) == 0) {
    uVar19 = IsDesktop();
    if (((uVar19 & 1) == 0) && (iVar14 = GetScreenSizeX(), 0x8fc < iVar14)) {
      fVar44 = 28.0;
    }
    else {
      fVar44 = 24.0;
    }
  }
  else {
    fVar44 = 46.0;
  }
  if (this[0x2cf9] == (NetAvatar)0x0) {
LAB_011768a8:
    uVar13 = *(uint *)(this + 0x138);
    if (bVar8) goto LAB_011768bc;
LAB_011768b0:
    if (this[0x2cfb] != (NetAvatar)0x0) goto LAB_011768bc;
    fVar46 = fVar44 * 0.8;
    if ((uVar13 & 0x1000000) == 0) {
      fVar46 = fVar44;
    }
  }
  else {
                    /* catch() { ... } // from try @ 01176390 with catch @ 0117687c */
    GuildRoleToShortString(&local_c8,*(undefined4 *)(this + 0x84));
    FUN_01c0bc68(&local_b8,&local_c8);
    if ((undefined8 *)(local_c8 + -0x18) == &DAT_025c2b50) goto LAB_011768a8;
    piVar36 = (int *)(local_c8 + -8);
    do {
      iVar14 = *piVar36;
      cVar6 = '\x01';
      bVar9 = (bool)ExclusiveMonitorPass(piVar36,0x10);
      if (bVar9) {
        *piVar36 = iVar14 + -1;
        cVar6 = ExclusiveMonitorsStatus();
      }
    } while (cVar6 != '\0');
                    /* catch() { ... } // from try @ 01178138 with catch @ 011785c4 */
    if (0 < iVar14) goto LAB_011768a8;
                    /* catch() { ... } // from try @ 01178128 with catch @ 011785c8 */
    operator_delete((undefined8 *)(local_c8 + -0x18));
    uVar13 = *(uint *)(this + 0x138);
    if (!bVar8) goto LAB_011768b0;
LAB_011768bc:
    fVar46 = fVar44 * 0.6;
  }
  fVar49 = 1.0;
  fVar44 = (float)EnforceMinimumFontLineToScreenRatio(0x3f800000,fVar46,0);
  uVar19 = IsDesktop();
  if (((uVar19 & 1) == 0) && (iVar14 = GetScreenSizeX(), 0x8fc < iVar14)) {
    fVar44 = (float)EnforceMinimumFontLineToScreenRatioAllowBig(0x3f800000,fVar46,0);
  }
  if (this[0x1ff8] == (NetAvatar)0x6) {
    uVar20 = *(undefined8 *)(this + 0x1ff0);
  }
  else {
    uVar20 = CONCAT44((float)((ulong)*(undefined8 *)(this + 0x10) >> 0x20) * 0.5 +
                      (float)((ulong)*(undefined8 *)(this + 8) >> 0x20),
                      (float)*(undefined8 *)(this + 0x10) * 0.5 + (float)*(undefined8 *)(this + 8));
  }
  sVar11 = *(short *)(this + 0x226);
                    /* try { // try from 01176938 to 0127696f has its CatchHandler @ 01176938
                       catch() { ... } // from try @ 01176938 with catch @ 01176938
                       catch() { ... } // from try @ 01176994 with catch @ 01176938
                       catch() { ... } // from try @ 01176a48 with catch @ 01176938 */
  fVar46 = (float)((ulong)uVar20 >> 0x20) + -32.0;
  if (((sVar11 == 0x2ef2) && (((byte)this[0x142] >> 5 & 1) != 0)) && (((byte)this[0x13a] & 1) == 0))
  {
    fVar46 = fVar46 + -18.0;
    fVar41 = fVar46;
  }
  else {
                    /* try { // try from 01176970 to 01276983 has its CatchHandler @ 01176e08 */
    sVar3 = *(short *)(this + 0x21e);
    fVar41 = fVar46;
    if (sVar3 != 0x2740) {
                    /* try { // try from 01176984 to 01276993 has its CatchHandler @ 01176d98 */
      if ((sVar3 == 0x6f4) && (((byte)this[0x13a] & 1) == 0)) {
                    /* try { // try from 01176994 to 012769c3 has its CatchHandler @ 01176938 */
        fVar41 = -24.0;
LAB_011769b4:
        fVar46 = fVar46 + fVar41;
      }
      else if ((sVar11 == 0x1876) && (((byte)this[0x13a] & 1) == 0)) {
        fVar41 = -16.0;
        goto LAB_011769b4;
      }
                    /* try { // try from 011769c4 to 012769d7 has its CatchHandler @ 01176d94 */
      if ((sVar11 == 0x2ef2) && (((byte)this[0x13a] & 1) == 0)) {
        fVar46 = fVar46 + -16.0;
                    /* try { // try from 011769d8 to 012769e7 has its CatchHandler @ 01176d5c */
      }
      sVar4 = *(short *)(this + 0x222);
      if (sVar4 == 0x2b84) {
        sVar37 = *(short *)(this + 0x22c);
                    /* try { // try from 011769fc to 01276a0f has its CatchHandler @ 01176c9c */
        bVar9 = (*(uint *)(this + 0x138) & 0x10000) != 0;
        fVar41 = fVar46 + -32.0;
        if (bVar9) {
          fVar41 = fVar46;
        }
        fVar48 = fVar46 + -32.0;
                    /* try { // try from 01176a10 to 01276a23 has its CatchHandler @ 01176c94 */
        if (bVar9) {
          fVar48 = fVar46;
        }
        fVar50 = fVar41 + -10.0;
        fVar42 = fVar41 + -10.0;
        if (sVar37 != 0x2c36) {
          fVar50 = fVar48;
          fVar42 = fVar41;
        }
      }
      else {
        sVar37 = *(short *)(this + 0x22c);
        fVar42 = fVar46 + -10.0;
        if (sVar37 != 0x2c36) {
          fVar42 = fVar46;
        }
                    /* try { // try from 01176a48 to 01276e13 has its CatchHandler @ 01176938 */
        fVar50 = fVar42;
        if (((sVar4 == 0x2c2c) || (sVar4 == 0x2c2a)) && (((byte)this[0x13a] & 1) == 0)) {
          fVar50 = fVar42 + -18.0;
          fVar42 = fVar42 + -18.0;
        }
      }
      if ((((sVar37 == 0x2de6) || (sVar37 == 0x2de8)) || (sVar3 == 0x305a)) &&
         (((byte)this[0x13a] & 1) == 0)) {
        fVar50 = fVar42 + -12.0;
        fVar42 = fVar50;
      }
      fVar41 = fVar42 + -16.0;
      fVar46 = fVar42 + -16.0;
      if (*(short *)(this + 0x21c) != 0x2cca) {
        fVar41 = fVar50;
        fVar46 = fVar42;
      }
      if ((*(short *)(this + 0x228) == 0x2d4a) ||
         (((sVar11 == 0x1568 && (sVar3 == 0x156c)) &&
          ((sVar4 == 0x156e &&
           ((*(short *)(this + 0x224) == 0x1570 && (*(short *)(this + 0x22a) == 0x156a)))))))) {
        fVar46 = fVar46 + -16.0;
        fVar41 = fVar46;
      }
    }
  }
  plVar39 = *(long **)(this + 0x2828);
  plVar40 = *(long **)(this + 0x2830);
  if (plVar39 != plVar40) {
    do {
      plVar22 = (long *)*plVar39;
      if (plVar22 != (long *)0x0) {
        fVar41 = (float)(**(code **)(*plVar22 + 0x2e0))(plVar22,this + 0x2c0);
        fVar46 = fVar46 - fVar41;
        fVar41 = fVar46;
      }
      plVar39 = plVar39 + 1;
    } while (plVar40 != plVar39);
  }
  lVar17 = GetBaseApp();
  RTFont::MeasureText((RTFont *)(lVar17 + 0x2e8),(string *)&local_b8,fVar44);
  fVar50 = 0.2;
  fVar42 = (float)uVar20 + 0.0;
  if (fVar44 <= 1.5) {
    fVar50 = 0.5;
  }
  fVar48 = fVar50 * (float)local_c8;
  if (fVar50 * (float)local_c8 <= fVar42) {
    fVar48 = fVar42;
  }
  lVar17 = GetTileMap();
  if ((float)*(int *)(lVar17 + 8) * 32.0 + (float)local_c8 * -0.5 < fVar48) {
    lVar17 = GetTileMap();
    fVar48 = (float)*(int *)(lVar17 + 8) * 32.0 + (float)local_c8 * -0.5;
  }
  fVar42 = local_c8._4_4_;
  if (local_c8._4_4_ <= fVar46) {
    fVar42 = fVar41;
  }
  lVar17 = GetTileMap();
  if ((float)*(int *)(lVar17 + 0xc) * 32.0 + local_c8._4_4_ * -0.5 < fVar42) {
    lVar17 = GetTileMap();
    fVar42 = (float)*(int *)(lVar17 + 0xc) * 32.0 + local_c8._4_4_ * -0.5;
  }
  uVar20 = GetCamera();
  local_128 = fVar48;
  local_124 = fVar42;
  WorldCamera::WorldToScreen(&local_e8,uVar20,&local_128);
  uVar19 = local_e8;
  if (*(int *)(this + 0x134) == 0) {
                    /* catch() { ... } // from try @ 011769d8 with catch @ 01176d5c */
    local_230 = (float *)((ulong)&local_e8 | 4);
  }
  else {
    fVar46 = local_e8._4_4_;
    lVar17 = GetCamera();
    uVar45 = *(undefined4 *)(lVar17 + 0x28);
    uVar47 = *(undefined4 *)(lVar17 + 0x2c);
    local_230 = (float *)((ulong)&local_e8 | 4);
    if (*(int *)(this + 0x134) == 1) {
      fVar41 = (float)SinPulseByMS(2000);
      pRVar23 = (ResourceManager *)GetResourceManager();
                    /* catch() { ... } // from try @ 011769c4 with catch @ 01176d94 */
                    /* catch() { ... } // from try @ 01176984 with catch @ 01176d98 */
      FUN_01c0b20c(&local_f0,"game/busy_chatting.rttex",&local_1b8);
      plVar39 = (long *)ResourceManager::GetSurfaceAnim(pRVar23,(string *)&local_f0,true);
      local_138 = 0;
                    /* catch() { ... } // from try @ 01176970 with catch @ 01176e08 */
      in_stack_fffffffffffffda0 =
           (undefined8 *)((ulong)in_stack_fffffffffffffda0 & 0xffffffffffffff00);
      local_130 = uVar45;
      local_12c = uVar47;
      (**(code **)(*plVar39 + 0x68))
                (uVar19 & 0xffffffff,fVar41 + fVar41 + fVar46,0,plVar39,0,0,&local_130,0,0xffffff64,
                 &local_138,0,in_stack_fffffffffffffda0,0,0);
                    /* try { // try from 01176e14 to 01276e4b has its CatchHandler @ 01176e14
                       catch() { ... } // from try @ 01176e14 with catch @ 01176e14
                       catch() { ... } // from try @ 01176ec4 with catch @ 01176e14
                       catch() { ... } // from try @ 01176f38 with catch @ 01176e14
                       catch() { ... } // from try @ 01176fa4 with catch @ 01176e14
                       catch() { ... } // from try @ 01177058 with catch @ 01176e14 */
      puVar24 = (undefined8 *)(local_f0 + -0x18);
      if (puVar24 != &DAT_025c2b50) {
        piVar36 = (int *)(local_f0 + -8);
        do {
          iVar14 = *piVar36;
          cVar6 = '\x01';
          bVar9 = (bool)ExclusiveMonitorPass(piVar36,0x10);
          if (bVar9) {
            *piVar36 = iVar14 + -1;
            cVar6 = ExclusiveMonitorsStatus();
          }
        } while (cVar6 != '\0');
LAB_01178778:
        if (iVar14 < 1) {
          operator_delete(puVar24);
        }
      }
    }
    else if (*(int *)(this + 0x134) == 2) {
      pRVar23 = (ResourceManager *)GetResourceManager();
      FUN_01c0b20c(&local_f0,"game/busy_brb.rttex",&local_1b8);
      plVar39 = (long *)ResourceManager::GetSurfaceAnim(pRVar23,(string *)&local_f0,true);
                    /* catch() { ... } // from try @ 01176a10 with catch @ 01176c94 */
                    /* catch() { ... } // from try @ 011769fc with catch @ 01176c9c */
                    /* catch() { ... } // from try @ 01176a24 with catch @ 01176ca0 */
      local_148 = 0;
      in_stack_fffffffffffffda0 =
           (undefined8 *)((ulong)in_stack_fffffffffffffda0 & 0xffffffffffffff00);
      local_140 = uVar45;
      local_13c = uVar47;
      (**(code **)(*plVar39 + 0x68))
                (uVar19 & 0xffffffff,fVar46,0,plVar39,0,0,&local_140,0,0xffffff64,&local_148,0,
                 in_stack_fffffffffffffda0,0,0);
      puVar24 = (undefined8 *)(local_f0 + -0x18);
      if (puVar24 != &DAT_025c2b50) {
        piVar36 = (int *)(local_f0 + -8);
        do {
          iVar14 = *piVar36;
          cVar6 = '\x01';
          bVar9 = (bool)ExclusiveMonitorPass(piVar36,0x10);
          if (bVar9) {
            *piVar36 = iVar14 + -1;
            cVar6 = ExclusiveMonitorsStatus();
          }
        } while (cVar6 != '\0');
        goto LAB_01178778;
      }
    }
  }
  local_e8._0_4_ = (float)local_e8 - (float)local_c8 * 0.5;
  if (*(long *)(this + 0x120) != 0) {
                    /* try { // try from 01176e4c to 01276e53 has its CatchHandler @ 011772b0 */
    local_e8._0_4_ = local_c8._4_4_ * 0.5 + (float)local_e8;
  }
  local_e8 = CONCAT44(local_e8._4_4_ - local_c8._4_4_ * 0.5,(float)local_e8);
  if (((byte)this[0x1fd] < 5) && (lVar17 = GetGameLogic(), *(char *)(lVar17 + 0x2f8) == '\0')) {
                    /* try { // try from 01176e6c to 01276e7f has its CatchHandler @ 011772ac */
    this[0x1fd] = (NetAvatar)0xff;
  }
  fVar46 = *(float *)(this + 0x1dc);
                    /* try { // try from 01176e84 to 01276ec3 has its CatchHandler @ 01177328 */
  if ((fVar46 < 1.0) && (0.0 < fVar46)) {
    if (fVar46 <= 0.5) {
      iVar35 = (int)(fVar46 * 512.0);
      iVar14 = 0xff;
      if (0xfe < iVar35) {
        iVar35 = 0xff;
      }
    }
    else {
      iVar14 = (int)((1.0 - fVar46) * 512.0);
      iVar35 = 0xff;
      if (0xfe < iVar14) {
        iVar14 = 0xff;
      }
    }
                    /* try { // try from 01176ec4 to 01276edf has its CatchHandler @ 01176e14 */
    local_150 = 0;
                    /* try { // try from 01176ee0 to 01276ef3 has its CatchHandler @ 011772a8 */
    DrawFilledRect(local_e8 & 0xffffffff,local_e8._4_4_,fVar46 * (float)local_c8,local_c8._4_4_,0,
                   iVar14 * 0x100 + iVar35 * 0x10000 | 0xff,&local_150);
  }
                    /* try { // try from 01176ef4 to 01276f37 has its CatchHandler @ 011772f0 */
  if ((*(long *)(this + 0xe8) == 0) && (lVar17 = GetApp(), 0x1a < *(int *)(lVar17 + 0xfc8))) {
    fVar46 = local_c8._4_4_;
    this_00 = (PlayerAdventure *)(this + 0x248);
    lVar17 = PlayerAdventure::GetItem(this_00,0);
    lVar25 = PlayerAdventure::GetItem(this_00,1);
    lVar26 = PlayerAdventure::GetItem(this_00,2);
                    /* try { // try from 01176f38 to 01276f5b has its CatchHandler @ 01176e14 */
    lVar27 = PlayerAdventure::GetItem(this_00,3);
    lVar28 = PlayerAdventure::GetItem(this_00,4);
    uVar15 = 2;
                    /* try { // try from 01176f5c to 01276f6f has its CatchHandler @ 01177230 */
    if (lVar25 == 0) {
      uVar15 = 1;
    }
    uVar2 = (uint)(lVar25 != 0);
    if (lVar17 != 0) {
      uVar2 = uVar15;
    }
    if (lVar26 != 0) {
      uVar2 = uVar2 + 1;
    }
                    /* try { // try from 01176f70 to 01276fa3 has its CatchHandler @ 0117726c */
    if (lVar27 != 0) {
      uVar2 = uVar2 + 1;
    }
    if (lVar28 != 0) {
      uVar2 = uVar2 + 1;
    }
    if (uVar2 != 0) {
      fVar41 = local_e8._4_4_ - local_c8._4_4_;
                    /* try { // try from 01176fa4 to 01276fbb has its CatchHandler @ 01176e14 */
      fVar42 = fVar46 * 0.03125 * 1.2;
                    /* try { // try from 01176fbc to 01276fcf has its CatchHandler @ 0117722c */
                    /* try { // try from 01176fd0 to 01276fff has its CatchHandler @ 01177234 */
      uVar15 = 0xffffffff;
      fVar46 = (float)local_e8 + (float)local_c8 * 0.5 +
               fVar42 * 32.0 * (float)(int)(uVar2 - 1) * -0.6;
      do {
        iVar14 = uVar15 + 1;
        lVar17 = PlayerAdventure::GetItem(this_00,iVar14);
        if (lVar17 != 0) {
          lVar17 = PlayerAdventure::GetItem(this_00,iVar14);
          lVar25 = GetItemInfoManager();
                    /* try { // try from 01177010 to 01277023 has its CatchHandler @ 011772a4 */
          uVar5 = *(ushort *)(lVar17 + 4);
          lVar17 = *(long *)(lVar25 + 8);
          pTVar29 = (TileSheetManager *)GetTileSheetManager();
                    /* try { // try from 01177028 to 01277057 has its CatchHandler @ 01177360 */
          this_02 = (Tile *)PlayerAdventure::GetItem(this_00,iVar14);
          uVar12 = Tile::GetItemID(this_02);
          uVar20 = TileSheetManager::GetTileSheetByID(pTVar29,uVar12,false);
          lVar17 = lVar17 + (ulong)uVar5 * 0x470;
                    /* try { // try from 01177058 to 012773c7 has its CatchHandler @ 01176e14 */
          local_160 = 0;
          in_stack_fffffffffffffda0 =
               (undefined8 *)((ulong)in_stack_fffffffffffffda0 & 0xffffffffffffff00);
          local_158 = fVar42;
          local_154 = fVar42;
          SurfaceAnim::BlitRotatedAnim
                    (fVar46,fVar41,0,uVar20,*(undefined1 *)(lVar17 + 0x30),
                     *(undefined1 *)(lVar17 + 0x31),&local_158,1,0xffffffff,&local_160,0,
                     in_stack_fffffffffffffda0,0,0);
          fVar46 = fVar42 * 32.0 * 1.2 + fVar46;
        }
        uVar15 = uVar15 + 1;
      } while (uVar15 < 4);
    }
  }
  if (bVar8) {
    bVar8 = 3 < *(ulong *)(CONCAT44(fStack_b4,local_b8) + -0x18);
  }
  else {
    bVar8 = false;
  }
  pNVar1 = this + 0x2cfd;
  if (*pNVar1 == (NetAvatar)0x0) {
    if (bVar8) {
      if ((byte)this[0x1fd] < 5) {
        lVar17 = GetBaseApp();
        RTFont::DrawScaledSolidColor
                  ((RTFont *)(lVar17 + 0x2e8),(float)local_e8 + 2.0,local_e8._4_4_ + 2.0,
                   (string *)&local_b8,fVar44,0x96,(deque *)0x0,(RenderBatcher *)0x0);
        lVar17 = GetBaseApp();
        fVar46 = (float)local_e8;
        fVar49 = local_e8._4_4_;
        uVar15 = BattleGetTeamColor((uchar)this[0x1fd]);
        RTFont::DrawScaledSolidColor
                  ((RTFont *)(lVar17 + 0x2e8),fVar46,fVar49,(string *)&local_b8,fVar44,uVar15,
                   (deque *)0x0,(RenderBatcher *)0x0);
      }
      else {
        fVar46 = (float)SinPulseByMS(16000);
                    /* catch() { ... } // from try @ 01177028 with catch @ 01177360 */
        fVar49 = (float)SinPulseByMS(12000);
        fVar41 = (float)SinPulseByMS(20000);
        lVar17 = CONCAT44(fStack_b4,local_b8);
        if (-1 < *(int *)(lVar17 + -8)) {
          FUN_01c0d4fc(&local_b8);
          lVar17 = CONCAT44(fStack_b4,local_b8);
        }
        if (*(char *)(lVar17 + 1) == '9') {
          lVar17 = GetBaseApp();
                    /* try { // try from 011773c8 to 012773ff has its CatchHandler @ 011773c8
                       catch() { ... } // from try @ 011773c8 with catch @ 011773c8
                       catch() { ... } // from try @ 01177424 with catch @ 011773c8
                       catch() { ... } // from try @ 011774dc with catch @ 011773c8 */
          RTFont::DrawScaledSolidColor
                    ((RTFont *)(lVar17 + 0x2e8),(float)local_e8 + 2.0,local_e8._4_4_ + 2.0,
                     (string *)&local_b8,fVar44,0x96,(deque *)0x0,(RenderBatcher *)0x0);
        }
        else {
          lVar17 = GetBaseApp();
          RTFont::DrawScaled((RTFont *)(lVar17 + 0x2e8),(float)local_e8 + 2.0,local_e8._4_4_ + 2.0,
                             (string *)&local_b8,fVar44,0xffffffff,(deque *)0x0,(RenderBatcher *)0x0
                            );
        }
        lVar17 = GetBaseApp();
        RTFont::DrawScaledSolidColor
                  ((RTFont *)(lVar17 + 0x2e8),(float)local_e8,local_e8._4_4_,(string *)&local_b8,
                   fVar44,(int)(ABS(fVar49) * 127.0 + 128.0) * 0x10000 +
                          (int)(ABS(fVar46) * 127.0 + 128.0) * 0x100 +
                          (int)(ABS(fVar41) * 127.0 + 128.0) * 0x1000000 | 0xff,(deque *)0x0,
                   (RenderBatcher *)0x0);
      }
    }
    else if (this[0x2cfa] == (NetAvatar)0x0) {
      if (this[0x2cfb] == (NetAvatar)0x0) {
                    /* try { // try from 01177fac to 01277fdb has its CatchHandler @ 01177f50 */
        if (((uVar13 >> 0x18 & 1) == 0) && (this[0x2cfc] != (NetAvatar)0x0)) {
          if ((byte)this[0x1fd] < 5) {
            lVar17 = GetBaseApp();
                    /* try { // try from 01177fdc to 01277fef has its CatchHandler @ 01178818 */
            RTFont::DrawScaledSolidColor
                      ((RTFont *)(lVar17 + 0x2e8),(float)local_e8 + 2.0,local_e8._4_4_ + 2.0,
                       (string *)&local_b8,fVar44,0x96,(deque *)0x0,(RenderBatcher *)0x0);
            lVar17 = GetBaseApp();
                    /* try { // try from 01177ff0 to 01277fff has its CatchHandler @ 011787e0 */
            fVar46 = (float)local_e8;
            fVar49 = local_e8._4_4_;
            uVar15 = BattleGetTeamColor((uchar)this[0x1fd]);
                    /* try { // try from 01178014 to 01278027 has its CatchHandler @ 01178678 */
            RTFont::DrawScaledSolidColor
                      ((RTFont *)(lVar17 + 0x2e8),fVar46,fVar49,(string *)&local_b8,fVar44,uVar15,
                       (deque *)0x0,(RenderBatcher *)0x0);
          }
          else {
            lVar17 = GetBaseApp();
                    /* try { // try from 011781d0 to 012781e3 has its CatchHandler @ 01178560 */
            RTFont::DrawScaledSolidColor
                      ((RTFont *)(lVar17 + 0x2e8),(float)local_e8,local_e8._4_4_,(string *)&local_b8
                       ,fVar44,0xffff,(deque *)0x0,(RenderBatcher *)0x0);
          }
        }
        else {
          lVar17 = GetApp();
          if (0.2 <= *(float *)(lVar17 + 0xfa8)) {
                    /* try { // try from 01178178 to 0127818b has its CatchHandler @ 01178564 */
            if ((uVar13 >> 0x18 & 1) == 0) {
              lVar17 = GetBaseApp();
              RTFont::DrawScaledSolidColor
                        ((RTFont *)(lVar17 + 0x2e8),(float)local_e8 + 1.0,local_e8._4_4_ + 1.0,
                         (string *)&local_b8,fVar44,0x96,(deque *)0x0,(RenderBatcher *)0x0);
            }
            else {
              lVar17 = GetBaseApp();
                    /* try { // try from 0117818c to 012781bf has its CatchHandler @ 011786b4 */
              RTFont::DrawScaledSolidColor
                        ((RTFont *)(lVar17 + 0x2e8),(float)local_e8 + 2.0,local_e8._4_4_ + 2.0,
                         (string *)&local_b8,fVar44,0xff,(deque *)0x0,(RenderBatcher *)0x0);
            }
          }
          if ((byte)this[0x1fd] < 5) {
            lVar17 = GetBaseApp();
            fVar46 = (float)local_e8;
            fVar49 = local_e8._4_4_;
            uVar15 = BattleGetTeamColor((uchar)this[0x1fd]);
            RTFont::DrawScaledSolidColor
                      ((RTFont *)(lVar17 + 0x2e8),fVar46,fVar49,(string *)&local_b8,fVar44,uVar15,
                       (deque *)0x0,(RenderBatcher *)0x0);
          }
          else {
            lVar17 = GetBaseApp();
            RTFont::DrawScaled((RTFont *)(lVar17 + 0x2e8),(float)local_e8,local_e8._4_4_,
                               (string *)&local_b8,fVar44,0xffffffff,(deque *)0x0,
                               (RenderBatcher *)0x0);
          }
        }
      }
      else if ((byte)this[0x1fd] < 5) {
        lVar17 = GetBaseApp();
                    /* try { // try from 01177400 to 01277413 has its CatchHandler @ 01177864 */
                    /* try { // try from 01177414 to 01277423 has its CatchHandler @ 011777f4 */
        RTFont::DrawScaledSolidColor
                  ((RTFont *)(lVar17 + 0x2e8),(float)local_e8 + 2.0,local_e8._4_4_ + 2.0,
                   (string *)&local_b8,fVar44,0x96,(deque *)0x0,(RenderBatcher *)0x0);
        lVar17 = GetBaseApp();
        fVar46 = (float)local_e8;
        fVar49 = local_e8._4_4_;
                    /* try { // try from 01177424 to 01277453 has its CatchHandler @ 011773c8 */
        uVar15 = BattleGetTeamColor((uchar)this[0x1fd]);
        RTFont::DrawScaledSolidColor
                  ((RTFont *)(lVar17 + 0x2e8),fVar46,fVar49,(string *)&local_b8,fVar44,uVar15,
                   (deque *)0x0,(RenderBatcher *)0x0);
      }
      else {
                    /* try { // try from 01178028 to 0127803b has its CatchHandler @ 01178670 */
        lVar17 = GetBaseApp();
                    /* try { // try from 0117803c to 0127805f has its CatchHandler @ 01178724 */
        RTFont::DrawScaledSolidColor
                  ((RTFont *)(lVar17 + 0x2e8),(float)local_e8 + 2.0,local_e8._4_4_ + 2.0,
                   (string *)&local_b8,fVar44,0x6ff0f9c8,(deque *)0x0,(RenderBatcher *)0x0);
        lVar17 = GetBaseApp();
                    /* try { // try from 01178080 to 01278093 has its CatchHandler @ 0117866c */
        RTFont::DrawScaledSolidColor
                  ((RTFont *)(lVar17 + 0x2e8),(float)local_e8,local_e8._4_4_,(string *)&local_b8,
                   fVar44,0x1e94f7ff,(deque *)0x0,(RenderBatcher *)0x0);
      }
    }
    else if ((byte)this[0x1fd] < 5) {
      lVar17 = GetBaseApp();
                    /* catch() { ... } // from try @ 01176ef4 with catch @ 011772f0 */
      RTFont::DrawScaledSolidColor
                ((RTFont *)(lVar17 + 0x2e8),(float)local_e8 + 2.0,local_e8._4_4_ + 2.0,
                 (string *)&local_b8,fVar44,0x96,(deque *)0x0,(RenderBatcher *)0x0);
      lVar17 = GetBaseApp();
      fVar46 = (float)local_e8;
      fVar49 = local_e8._4_4_;
                    /* catch() { ... } // from try @ 01176e84 with catch @ 01177328 */
      uVar15 = BattleGetTeamColor((uchar)this[0x1fd]);
      RTFont::DrawScaledSolidColor
                ((RTFont *)(lVar17 + 0x2e8),fVar46,fVar49,(string *)&local_b8,fVar44,uVar15,
                 (deque *)0x0,(RenderBatcher *)0x0);
    }
    else {
                    /* try { // try from 01177454 to 01277467 has its CatchHandler @ 011777f0 */
      fVar46 = (float)SinPulseByMS(8000);
      lVar17 = GetBaseApp();
                    /* try { // try from 01177468 to 01277477 has its CatchHandler @ 011777b8 */
      fVar46 = fVar44 * (ABS(fVar46) * 0.175 + 1.0);
                    /* try { // try from 0117748c to 0127749f has its CatchHandler @ 011776f8 */
                    /* try { // try from 011774a0 to 012774b3 has its CatchHandler @ 011776f0 */
      RTFont::DrawScaledSolidColor
                ((RTFont *)(lVar17 + 0x2e8),(float)local_e8 + 2.0,local_e8._4_4_ + 2.0,
                 (string *)&local_b8,fVar46,0x86620396,(deque *)0x0,(RenderBatcher *)0x0);
      lVar17 = GetBaseApp();
                    /* try { // try from 011774b4 to 012774db has its CatchHandler @ 011776fc */
      RTFont::DrawScaledSolidColor
                ((RTFont *)(lVar17 + 0x2e8),(float)local_e8,local_e8._4_4_,(string *)&local_b8,
                 fVar46,0xffff0096,(deque *)0x0,(RenderBatcher *)0x0);
    }
  }
  else if ((byte)this[0x1fd] < 5) {
    lVar17 = GetBaseApp();
    RTFont::DrawScaledSolidColor
              ((RTFont *)(lVar17 + 0x2e8),(float)local_e8 + 2.0,local_e8._4_4_ + 2.0,
               (string *)&local_b8,fVar44,0x96,(deque *)0x0,(RenderBatcher *)0x0);
    lVar17 = GetBaseApp();
    fVar46 = (float)local_e8;
    fVar49 = local_e8._4_4_;
    uVar15 = BattleGetTeamColor((uchar)this[0x1fd]);
    RTFont::DrawScaledSolidColor
              ((RTFont *)(lVar17 + 0x2e8),fVar46,fVar49,(string *)&local_b8,fVar44,uVar15,
               (deque *)0x0,(RenderBatcher *)0x0);
  }
  else {
    if (!bVar8) {
      fVar46 = (float)SinPulseByMS(8000);
      fVar49 = ABS(fVar46) * 0.175 + 0.9;
    }
    lVar17 = GetBaseApp();
                    /* catch() { ... } // from try @ 01176fbc with catch @ 0117722c */
                    /* catch() { ... } // from try @ 01176f5c with catch @ 01177230 */
                    /* catch() { ... } // from try @ 01176fd0 with catch @ 01177234 */
    RTFont::DrawScaledRainbowColor
              ((RTFont *)(lVar17 + 0x2e8),(float)local_e8 + 1.2,local_e8._4_4_ + 1.2,
               (string *)&local_b8,fVar44 * fVar49,(deque *)0x0,(RenderBatcher *)0x0);
    lVar17 = GetBaseApp();
    RTFont::DrawScaledRainbowColor
              ((RTFont *)(lVar17 + 0x2e8),(float)local_e8,local_e8._4_4_,(string *)&local_b8,
               fVar44 * fVar49,(deque *)0x0,(RenderBatcher *)0x0);
  }
  lVar17 = GetGameLogic();
  if (*(int *)(lVar17 + 0x288) != 0) {
    lVar17 = GetItemInfoManager();
    lVar25 = GetGameLogic();
    if (*(int *)(*(long *)(lVar17 + 8) + (long)*(int *)(lVar25 + 0x288) * 0x470 + 4) == 1) {
      lVar17 = GetApp();
      pSVar30 = (Surface *)(lVar17 + 0xf40);
      if ((*(short *)(lVar17 + 0xf58) == -1) && (*(long *)(*(long *)(lVar17 + 0xf80) + -0x18) == 0))
      {
        FUN_01c0b20c(&local_168,"game/tile_grid_overlay.rttex",&local_120);
        Surface::LoadFile(pSVar30,&local_168,1);
        if ((undefined8 *)(local_168 + -0x18) != &DAT_025c2b50) {
          piVar36 = (int *)(local_168 + -8);
          do {
            iVar14 = *piVar36;
            cVar6 = '\x01';
            bVar8 = (bool)ExclusiveMonitorPass(piVar36,0x10);
            if (bVar8) {
              *piVar36 = iVar14 + -1;
              cVar6 = ExclusiveMonitorsStatus();
            }
          } while (cVar6 != '\0');
          if (iVar14 < 1) {
            operator_delete((undefined8 *)(local_168 + -0x18));
          }
        }
        (**(code **)(*(long *)pSVar30 + 0x58))(pSVar30,0x20,0x20);
        Surface::SetSmoothing(pSVar30,false);
      }
      fVar41 = (float)SinPulseByMS(1000);
                    /* catch() { ... } // from try @ 011774a0 with catch @ 011776f0 */
      fVar46 = (float)local_e8;
      fVar49 = (float)local_c8;
                    /* catch() { ... } // from try @ 0117748c with catch @ 011776f8 */
                    /* catch() { ... } // from try @ 011774b4 with catch @ 011776fc */
      fVar42 = (float)iPadMapX(5.0);
      fVar42 = fVar46 + fVar49 + fVar42;
      *(float *)(this + 0x214) = fVar42;
      fVar46 = *local_230;
      *(float *)(this + 0x218) = fVar46;
      fVar49 = local_c8._4_4_ * 0.03125 * 1.2;
      if ((uVar13 >> 0x18 & 1) != 0) {
        fVar46 = (float)iPadMapY(2.0);
        *(float *)(this + 0x214) = *(float *)(this + 0x214) - fVar46;
        fVar46 = (float)iPadMapY(3.0);
        fVar42 = *(float *)(this + 0x214);
        fVar49 = fVar49 * 1.5;
        fVar46 = *(float *)(this + 0x218) - fVar46;
        *(float *)(this + 0x218) = fVar46;
      }
      fVar42 = fVar42 + *(float *)(lVar17 + 0xf98) * fVar49 * 0.5;
      *(float *)(this + 0x214) = fVar42;
      fVar46 = fVar46 + fVar49 * 0.5 * *(float *)(lVar17 + 0xf9c);
      *(float *)(this + 0x218) = fVar46;
      if ((uVar13 >> 0x18 & 1) == 0) {
        local_188 = 0;
                    /* catch() { ... } // from try @ 01177400 with catch @ 01177864 */
        in_stack_fffffffffffffda0 =
             (undefined8 *)((ulong)in_stack_fffffffffffffda0 & 0xffffffffffffff00);
        local_180 = fVar49;
        fStack_17c = fVar49;
        SurfaceAnim::BlitRotatedAnim
                  (fVar42,fVar46,0,pSVar30,2,0,&local_180,1,(int)(fVar41 * 60.0 + 190.0) + -0x100,
                   &local_188,0,in_stack_fffffffffffffda0,0,0);
      }
      else {
        fVar46 = (float)SinPulseByMS(1000);
                    /* catch() { ... } // from try @ 01177468 with catch @ 011777b8 */
        uVar45 = *(undefined4 *)(this + 0x214);
        uVar47 = *(undefined4 *)(this + 0x218);
        local_170 = fVar49;
        fStack_16c = fVar49;
        fVar49 = (float)SinPulseByMS(3000);
        local_178 = 0;
                    /* catch() { ... } // from try @ 01177454 with catch @ 011777f0 */
                    /* catch() { ... } // from try @ 01177414 with catch @ 011777f4 */
        in_stack_fffffffffffffda0 =
             (undefined8 *)((ulong)in_stack_fffffffffffffda0 & 0xffffffffffffff00);
        SurfaceAnim::BlitRotatedAnim
                  (uVar45,uVar47,fVar49 * 20.0,pSVar30,2,0,&local_170,1,
                   (int)(fVar46 * 60.0 + 190.0) + -0x7f008000,&local_178,0,in_stack_fffffffffffffda0
                   ,0,0);
      }
    }
  }
                    /* catch() { ... } // from try @ 011778a8 with catch @ 01177870 */
  if (*(int *)(this + 0x1f0) == 0) {
LAB_01177b28:
                    /* try { // try from 01177b2c to 01277b43 has its CatchHandler @ 0117799c */
    if (((byte)this[0x1fd] < 5) || (((byte)this[0x13a] & 0x60) != 0)) {
      pRVar23 = (ResourceManager *)GetResourceManager();
                    /* try { // try from 01177b44 to 01277b57 has its CatchHandler @ 01177db4 */
      uVar20 = GetApp();
                    /* try { // try from 01177b58 to 01277b87 has its CatchHandler @ 01177dbc */
      FUN_01c0b20c(&local_1c0,"interface/flags/game_icons.rttex",&local_1b8);
      App::GetSmartFileName(&local_f0,uVar20,&local_1c0);
      pSVar30 = (Surface *)ResourceManager::GetSurfaceAnim(pRVar23,(string *)&local_f0,false);
                    /* try { // try from 01177b98 to 01277bab has its CatchHandler @ 01177e2c */
      if ((undefined8 *)(local_f0 + -0x18) != &DAT_025c2b50) {
        piVar36 = (int *)(local_f0 + -8);
        do {
          iVar14 = *piVar36;
          cVar6 = '\x01';
          bVar8 = (bool)ExclusiveMonitorPass(piVar36,0x10);
          if (bVar8) {
            *piVar36 = iVar14 + -1;
            cVar6 = ExclusiveMonitorsStatus();
          }
        } while (cVar6 != '\0');
        if (iVar14 < 1) {
                    /* catch() { ... } // from try @ 011780e0 with catch @ 01178658 */
          operator_delete(local_f0 + -0x18);
        }
      }
      if ((undefined8 *)(local_1c0 + -0x18) != &DAT_025c2b50) {
        piVar36 = (int *)(local_1c0 + -8);
        do {
          iVar14 = *piVar36;
          cVar6 = '\x01';
          bVar8 = (bool)ExclusiveMonitorPass(piVar36,0x10);
          if (bVar8) {
            *piVar36 = iVar14 + -1;
            cVar6 = ExclusiveMonitorsStatus();
          }
        } while (cVar6 != '\0');
                    /* catch() { ... } // from try @ 01178080 with catch @ 0117866c */
                    /* catch() { ... } // from try @ 01178028 with catch @ 01178670 */
        if (iVar14 < 1) {
                    /* catch() { ... } // from try @ 01178014 with catch @ 01178678 */
          operator_delete((undefined8 *)(local_1c0 + -0x18));
        }
      }
                    /* catch() { ... } // from try @ 011781e4 with catch @ 0117867c */
      if (pSVar30 == (Surface *)0x0) {
        LogMsg("Error loading team icons");
        goto LAB_0117868c;
      }
      (**(code **)(*(long *)pSVar30 + 0x58))(pSVar30,0x10,0x10);
      Surface::SetSmoothing(pSVar30,false);
      fVar44 = (float)SurfaceAnim::GetAspectRatio((SurfaceAnim *)pSVar30);
                    /* try { // try from 01177be0 to 01277f4f has its CatchHandler @ 0117799c */
      local_c8 = CONCAT44(local_c8._4_4_,fVar44 * local_c8._4_4_);
      fVar44 = (float)iPadMapX(7.0);
      fVar44 = (float)local_e8 - fVar44;
      local_e8 = CONCAT44(local_e8._4_4_,fVar44);
      uVar20 = CONCAT44((float)((ulong)local_c8 >> 0x20) /
                        (float)((ulong)*(undefined8 *)(pSVar30 + 0x58) >> 0x20),
                        (float)local_c8 / (float)*(undefined8 *)(pSVar30 + 0x58));
      uVar51 = (uint7)((ulong)in_stack_fffffffffffffda0 >> 8);
      if ((byte)this[0x1fd] < 5) {
        local_1e0 = 0;
        local_1d8 = uVar20;
        (**(code **)(*(long *)pSVar30 + 0x68))
                  (fVar44,local_e8._4_4_,0,pSVar30,this[0x1fd],0,&local_1d8,3,0xffffffff,&local_1e0,
                   0,(ulong)uVar51 << 8,0,0);
      }
      else {
        local_1d0 = 0;
        local_1c8 = uVar20;
        (**(code **)(*(long *)pSVar30 + 0x68))
                  (fVar44,local_e8._4_4_,0,pSVar30,5,0,&local_1c8,3,0xffffffff,&local_1d0,0,
                   (ulong)uVar51 << 8,0,0);
      }
    }
    else if (((this[0x2cf9] == (NetAvatar)0x0) || (*(int *)(this + 0x78) == 0)) ||
            (iVar14 = *(int *)(this + 0x80), iVar14 == 0)) {
      pSVar34 = *(SurfaceAnim **)(this + 0x120);
                    /* catch() { ... } // from try @ 01177b98 with catch @ 01177e2c */
                    /* catch() { ... } // from try @ 01177a68 with catch @ 01177e30 */
      if ((pSVar34 != (SurfaceAnim *)0x0) &&
         ((*(short *)(pSVar34 + 0x18) != -1 || (*(long *)(*(long *)(pSVar34 + 0x40) + -0x18) != 0)))
         ) {
                    /* catch() { ... } // from try @ 011779f4 with catch @ 01177e34 */
        fVar44 = (float)SurfaceAnim::GetAspectRatio(pSVar34);
                    /* catch() { ... } // from try @ 011779d4 with catch @ 01177e38 */
        fVar46 = local_c8._4_4_;
        fVar49 = (float)iPadMapX(7.0);
        lVar17 = *(long *)(this + 0x120);
        fVar41 = (fVar44 * fVar46) / *(float *)(lVar17 + 0x58);
                    /* catch() { ... } // from try @ 01177a7c with catch @ 01177e78 */
        fVar46 = fVar46 / *(float *)(lVar17 + 0x5c);
        local_e8 = CONCAT44(local_e8._4_4_ + *(float *)(lVar17 + 0x5c) * 0.5 * fVar46,
                            ((float)local_e8 - fVar49) - *(float *)(lVar17 + 0x58) * 0.5 * fVar41);
        fVar49 = fVar41 * 1.25;
        fVar44 = fVar46 * 1.25;
        if ((uVar13 & 0x1000000) == 0) {
          fVar49 = fVar41;
          fVar44 = fVar46;
        }
        if (*pNVar1 == (NetAvatar)0x0) {
                    /* try { // try from 01178098 to 012780c3 has its CatchHandler @ 011786ec */
          if ((this[0x2cfa] != (NetAvatar)0x0) || (this[0x2cfb] != (NetAvatar)0x0)) {
            fVar46 = (float)SinPulseByMS(8000);
            lVar17 = *(long *)(this + 0x120);
            *(undefined4 *)(lVar17 + 0x34) = 1;
                    /* try { // try from 011780c4 to 012780df has its CatchHandler @ 01177f50 */
            local_200 = fVar49 + ABS(fVar46) * 0.3;
            fStack_1fc = fVar44 + ABS(fVar46) * 0.3;
                    /* try { // try from 011780e0 to 012780e3 has its CatchHandler @ 01178658 */
                    /* try { // try from 011780e8 to 012780f7 has its CatchHandler @ 01178630 */
            Surface::BlitScaled(local_e8 & 0xffffffff,local_e8._4_4_,0,lVar17,&local_200,1,
                                0xffffffff,0,0,0);
            lVar17 = *(long *)(this + 0x120);
                    /* try { // try from 011780f8 to 0127810f has its CatchHandler @ 01177f50 */
            *(undefined4 *)(lVar17 + 0x34) = 2;
            if (this[0x2cfb] != (NetAvatar)0x0) {
                    /* try { // try from 01178110 to 01278123 has its CatchHandler @ 0117862c */
              fVar46 = (float)SinPulseByMS(4000);
              lVar17 = *(long *)(this + 0x120);
                    /* try { // try from 01178128 to 01278137 has its CatchHandler @ 011785c8 */
              fVar49 = fVar49 + fVar49 + ABS(fVar46) * 0.25;
              fVar44 = fVar44 + fVar44 + ABS(fVar46) * 0.25;
                    /* try { // try from 01178138 to 0127814b has its CatchHandler @ 011785c4 */
            }
          }
        }
        else {
                    /* catch() { ... } // from try @ 01177a0c with catch @ 01177eb0 */
          fVar46 = (float)SinPulseByMS(8000);
          local_e8 = CONCAT44(local_e8._4_4_,(float)local_e8 + -4.0);
          fVar41 = (float)SinPulseByMS(16000);
          fVar42 = (float)SinPulseByMS(12000);
                    /* catch() { ... } // from try @ 01177bb0 with catch @ 01177ee8 */
          fVar50 = (float)SinPulseByMS(20000);
          local_1f8 = (fVar49 + ABS(fVar46) * 0.25) * 0.9;
          fStack_1f4 = (fVar44 + ABS(fVar46) * 0.25) * 0.9;
          lVar17 = *(long *)(this + 0x120);
          *(undefined4 *)(lVar17 + 0x34) = 1;
                    /* try { // try from 01177f50 to 01277f87 has its CatchHandler @ 01177f50
                       catch() { ... } // from try @ 01177f50 with catch @ 01177f50
                       catch() { ... } // from try @ 01177fac with catch @ 01177f50
                       catch() { ... } // from try @ 011780c4 with catch @ 01177f50
                       catch() { ... } // from try @ 011780f8 with catch @ 01177f50
                       catch() { ... } // from try @ 01178218 with catch @ 01177f50 */
                    /* try { // try from 01177f88 to 01277f9b has its CatchHandler @ 0117888c */
          Surface::BlitScaled(local_e8 & 0xffffffff,local_e8._4_4_,0,lVar17,&local_1f8,1,
                              (int)(ABS(fVar42) * 127.0 + 128.0) * 0x10000 +
                              (int)(ABS(fVar41) * 127.0 + 128.0) * 0x100 +
                              (int)(ABS(fVar50) * 127.0 + 128.0) * 0x1000000 | 0xff,0,0,0);
          lVar17 = *(long *)(this + 0x120);
          *(undefined4 *)(lVar17 + 0x34) = 2;
                    /* try { // try from 01177f9c to 01277fab has its CatchHandler @ 0117881c */
        }
        local_208 = fVar49;
        fStack_204 = fVar44;
                    /* try { // try from 0117814c to 01278157 has its CatchHandler @ 01178568 */
        Surface::BlitScaled(local_e8 & 0xffffffff,local_e8._4_4_,0,lVar17,&local_208,1,0xffffffff,0,
                            0,0);
      }
    }
    else {
      pIVar31 = (ItemInfoManager *)GetItemInfoManager();
      pIVar32 = (ItemInfo *)ItemInfoManager::GetItemByIDSafe(pIVar31,iVar14 >> 0x10);
      pIVar31 = (ItemInfoManager *)GetItemInfoManager();
      pIVar33 = (ItemInfo *)ItemInfoManager::GetItemByIDSafe(pIVar31,(int)(short)(ushort)iVar14);
      pTVar29 = (TileSheetManager *)GetTileSheetManager();
      pSVar34 = (SurfaceAnim *)
                TileSheetManager::GetTileSheetByID(pTVar29,(ushort)((uint)iVar14 >> 0x10),true);
      pTVar29 = (TileSheetManager *)GetTileSheetManager();
      lVar17 = TileSheetManager::GetTileSheetByID(pTVar29,(ushort)iVar14,true);
      if ((pSVar34 != (SurfaceAnim *)0x0) && (lVar17 != 0)) {
        fVar46 = (float)SurfaceAnim::GetAspectRatio(pSVar34);
        fVar44 = local_c8._4_4_;
        fVar49 = (float)iPadMapX(7.0);
        fVar46 = ((fVar46 * fVar44) / *(float *)(pSVar34 + 0x58)) * 1.5;
        fVar44 = (fVar44 / *(float *)(pSVar34 + 0x5c)) * 1.5;
        local_e8 = CONCAT44(local_e8._4_4_ + *(float *)(pSVar34 + 0x5c) * -0.25 * fVar44,
                            ((float)local_e8 - fVar49) - *(float *)(pSVar34 + 0x58) * fVar46);
        if (iVar14 >> 0x10 == 0) {
          local_f0 = (undefined1 *)((ulong)local_f0._4_4_ << 0x20);
          local_120 = 0;
        }
        else {
          local_f0 = (undefined1 *)((ulong)local_f0._4_4_ << 0x20);
          local_120 = 0;
          GetFramesFromItemInfo(pIVar32,(int *)&local_f0,&local_120);
          fStack_1e4 = *local_230;
          local_1e8 = (float)local_e8;
                    /* catch() { ... } // from try @ 01177b44 with catch @ 01177db4 */
                    /* catch() { ... } // from try @ 01177ae4 with catch @ 01177db8 */
                    /* catch() { ... } // from try @ 01177b58 with catch @ 01177dbc */
          RenderGUIItem(fVar46,pIVar32,&local_1e8,0xffffffff,0xffffffff,0,0,0);
          fVar49 = *(float *)(lVar17 + 0x58) * 0.5;
          fVar41 = fVar46 * *(float *)(pSVar34 + 0x58) * 0.5;
          fVar46 = fVar46 * 0.6;
                    /* catch() { ... } // from try @ 01177af8 with catch @ 01177df4 */
          local_e8 = CONCAT44((fVar44 * *(float *)(pSVar34 + 0x58) * 0.5 + local_e8._4_4_) -
                              fVar44 * 0.6 * fVar49,((float)local_e8 + fVar41) - fVar46 * fVar49);
        }
                    /* try { // try from 011781e4 to 01278217 has its CatchHandler @ 0117867c */
        GetFramesFromItemInfo(pIVar33,(int *)&local_f0,&local_120);
        fStack_1ec = *local_230;
        local_1f0 = (float)local_e8;
                    /* try { // try from 01178218 to 01278897 has its CatchHandler @ 01177f50 */
        RenderGUIItem(fVar46,pIVar33,&local_1f0,0xffffffff,0xffffffff,0,0,0);
      }
    }
    if (*(int *)(this + 0x2d00) != 6) {
      local_f0 = &DAT_025c2b68;
      GetRoleIconFileName(*(int *)(this + 0x2d00),&local_f0);
      pRVar23 = (ResourceManager *)GetResourceManager();
      pSVar34 = (SurfaceAnim *)ResourceManager::GetSurfaceAnim(pRVar23,(string *)&local_f0,false);
      if (pSVar34 != (SurfaceAnim *)0x0) {
        fVar46 = (float)SurfaceAnim::GetAspectRatio(pSVar34);
        fVar44 = local_c8._4_4_;
        fVar49 = (float)iPadMapX(7.0);
        fVar41 = (float)*(undefined8 *)(pSVar34 + 0x58);
        fVar42 = (fVar46 * fVar44) / fVar41;
        fVar44 = fVar44 / (float)((ulong)*(undefined8 *)(pSVar34 + 0x58) >> 0x20);
        uVar20 = CONCAT44(fVar44,fVar42);
        fVar46 = ((float)local_e8 - fVar49) - fVar41 * fVar42;
        if ((uVar13 >> 0x18 & 1) != 0) {
          uVar20 = NEON_fmov(0x3fa00000,4);
          uVar20 = CONCAT44(fVar44 * (float)((ulong)uVar20 >> 0x20),fVar42 * (float)uVar20);
          fVar46 = fVar46 + fVar49 * -1.25;
        }
        local_e8 = CONCAT44((int)(local_e8 >> 0x20),fVar46);
        fVar44 = (float)((ulong)uVar20 >> 0x20);
        if ((this[0x2cfa] == (NetAvatar)0x0) && (this[0x2cfb] == (NetAvatar)0x0)) {
          if (*pNVar1 != (NetAvatar)0x0) {
            fVar46 = (float)SinPulseByMS(8000);
            fVar49 = (float)SinPulseByMS(16000);
            fVar41 = (float)SinPulseByMS(12000);
            fVar42 = (float)SinPulseByMS(20000);
            lVar17 = *(long *)(this + 0x120);
            local_218 = CONCAT44(fVar44 + ABS(fVar46) * 0.25,(float)uVar20 + ABS(fVar46) * 0.25);
            *(undefined4 *)(lVar17 + 0x34) = 1;
            Surface::BlitScaled(local_e8 & 0xffffffff,local_e8._4_4_,0,lVar17,&local_218,1,
                                (int)(ABS(fVar41) * 127.0 + 128.0) * 0x10000 +
                                (int)(ABS(fVar49) * 127.0 + 128.0) * 0x100 +
                                (int)(ABS(fVar42) * 127.0 + 128.0) * 0x1000000 | 0xff,0,0,0);
            pSVar38 = (SurfaceAnim *)(*(long *)(this + 0x120) + 0x34);
            goto LAB_0117833c;
          }
        }
        else {
          fVar46 = (float)SinPulseByMS(8000);
          pSVar38 = pSVar34 + 0x34;
          *(undefined4 *)pSVar38 = 1;
          local_210 = CONCAT44(fVar44 + ABS(fVar46) * 0.3,(float)uVar20 + ABS(fVar46) * 0.3);
          Surface::BlitScaled(local_e8 & 0xffffffff,local_e8._4_4_,0,pSVar34,&local_210,1,0xffffffff
                              ,0,0,0);
LAB_0117833c:
          *(undefined4 *)pSVar38 = 2;
          fVar46 = (float)local_e8;
        }
        local_220 = uVar20;
        Surface::BlitScaled(fVar46,local_e8._4_4_,0,pSVar34,&local_220,1,0xffffffff,0,0,0);
      }
      puVar24 = (undefined8 *)(local_f0 + -0x18);
      if (puVar24 != &DAT_025c2b50) {
        piVar36 = (int *)(local_f0 + -8);
        do {
          iVar14 = *piVar36;
          cVar6 = '\x01';
          bVar8 = (bool)ExclusiveMonitorPass(piVar36,0x10);
          if (bVar8) {
            *piVar36 = iVar14 + -1;
            cVar6 = ExclusiveMonitorsStatus();
          }
        } while (cVar6 != '\0');
        goto LAB_01178734;
      }
    }
  }
  else {
    uVar20 = GetApp();
                    /* try { // try from 0117788c to 0127789f has its CatchHandler @ 01177998 */
    FUN_01c0b20c(&local_190,"interface/flags/faction_icons.rttex",&local_1b8);
                    /* try { // try from 011778a0 to 012778a7 has its CatchHandler @ 01177928 */
    App::GetSmartFileName(&local_f0,uVar20,&local_190);
                    /* try { // try from 011778a8 to 0127799b has its CatchHandler @ 01177870 */
    if ((undefined8 *)(local_190 + -0x18) != &DAT_025c2b50) {
      piVar36 = (int *)(local_190 + -8);
      do {
        iVar14 = *piVar36;
                    /* catch() { ... } // from try @ 011781d0 with catch @ 01178560 */
        cVar6 = '\x01';
        bVar8 = (bool)ExclusiveMonitorPass(piVar36,0x10);
        if (bVar8) {
          *piVar36 = iVar14 + -1;
          cVar6 = ExclusiveMonitorsStatus();
        }
                    /* catch() { ... } // from try @ 01178178 with catch @ 01178564 */
      } while (cVar6 != '\0');
                    /* catch() { ... } // from try @ 01178110 with catch @ 0117862c */
                    /* catch() { ... } // from try @ 011780e8 with catch @ 01178630 */
      if (iVar14 < 1) {
        operator_delete((undefined8 *)(local_190 + -0x18));
      }
    }
    pRVar23 = (ResourceManager *)GetResourceManager();
    pSVar30 = (Surface *)ResourceManager::GetSurfaceAnim(pRVar23,(string *)&local_f0,false);
    if ((pSVar30 != (Surface *)0x0) &&
       ((*(short *)(pSVar30 + 0x18) != -1 || (*(long *)(*(long *)(pSVar30 + 0x40) + -0x18) != 0))))
    {
      (**(code **)(*(long *)pSVar30 + 0x58))(pSVar30,0x10,0x10);
      Surface::SetSmoothing(pSVar30,false);
      fVar46 = (float)local_e8;
      fVar49 = local_e8._4_4_;
      fVar41 = 26.6;
      if ((uVar13 & 0x1000000) == 0) {
        fVar41 = 20.0;
      }
                    /* catch() { ... } // from try @ 011778a0 with catch @ 01177928 */
      fVar41 = (float)iPadMapY(fVar41);
      fVar42 = 15.960001;
      if ((uVar13 & 0x1000000) == 0) {
        fVar42 = 12.0;
      }
      fVar42 = (float)iPadMapX(fVar42);
      fVar50 = (float)SinPulseByMS(1000);
      iVar14 = *(int *)(this + 500);
      iVar35 = *(int *)(this + 0x1f0);
      fVar46 = (fVar46 - fVar42) - *(float *)(pSVar30 + 0x58) * 0.5;
      fVar49 = (fVar49 - fVar41) + *(float *)(pSVar30 + 0x5c) * 0.5;
      if (iVar14 < 2) {
        local_1a8 = NEON_fmov(0x3fc00000,4);
                    /* try { // try from 01177a4c to 01277a67 has its CatchHandler @ 0117799c */
        local_1b0 = 0;
                    /* try { // try from 01177a68 to 01277a7b has its CatchHandler @ 01177e30 */
                    /* try { // try from 01177a7c to 01277abf has its CatchHandler @ 01177e78 */
        in_stack_fffffffffffffda0 =
             (undefined8 *)((ulong)in_stack_fffffffffffffda0 & 0xffffffffffffff00);
        (**(code **)(*(long *)pSVar30 + 0x68))
                  (fVar46,fVar49,0,pSVar30,iVar35 + -1,0 < iVar14,&local_1a8,1,0xffffffff,&local_1b0
                   ,0,in_stack_fffffffffffffda0,0,0);
      }
      else {
        local_198 = NEON_fmov(0x3fc00000,4);
                    /* catch() { ... } // from try @ 0117788c with catch @ 01177998 */
                    /* try { // try from 0117799c to 012779d3 has its CatchHandler @ 0117799c
                       catch() { ... } // from try @ 0117799c with catch @ 0117799c
                       catch() { ... } // from try @ 01177a4c with catch @ 0117799c
                       catch() { ... } // from try @ 01177ac0 with catch @ 0117799c
                       catch() { ... } // from try @ 01177b2c with catch @ 0117799c
                       catch() { ... } // from try @ 01177be0 with catch @ 0117799c */
        fVar41 = (float)SinPulseByMS(3000);
        local_1a0 = 0;
                    /* try { // try from 011779d4 to 012779db has its CatchHandler @ 01177e38 */
                    /* try { // try from 011779f4 to 01277a07 has its CatchHandler @ 01177e34 */
        in_stack_fffffffffffffda0 =
             (undefined8 *)((ulong)in_stack_fffffffffffffda0 & 0xffffffffffffff00);
        SurfaceAnim::BlitRotatedAnim
                  (fVar46,fVar49,fVar41 * 20.0,pSVar30,iVar35 + -1,0 < iVar14,&local_198,1,
                   (int)(fVar50 * 60.0 + 190.0) + -0x100,&local_1a0,0,in_stack_fffffffffffffda0,0,0)
        ;
      }
      uVar15 = 0xff00ff;
      if (*(int *)(this + 500) < 2) {
        uVar15 = 0xffffffff;
      }
      if (0 < *(int *)(this + 500)) {
        toString<int>(*(int *)(this + 0x1f8));
        lVar17 = GetBaseApp();
                    /* try { // try from 01177ac0 to 01277ae3 has its CatchHandler @ 0117799c */
        RTFont::MeasureText((RTFont *)(lVar17 + 0x2e8),(string *)&local_120,fVar44);
        lVar17 = GetBaseApp();
                    /* try { // try from 01177ae4 to 01277af7 has its CatchHandler @ 01177db8 */
                    /* try { // try from 01177af8 to 01277b2b has its CatchHandler @ 01177df4 */
        RTFont::DrawScaledSolidColor
                  ((RTFont *)(lVar17 + 0x2e8),fVar46 + local_1b8 * -0.5,
                   (fVar49 - local_c8._4_4_) - fStack_1b4,(string *)&local_120,fVar44,uVar15,
                   (deque *)0x0,(RenderBatcher *)0x0);
        puVar24 = (undefined8 *)(CONCAT44(uStack_11c,local_120) + -0x18);
        if (puVar24 != &DAT_025c2b50) {
          piVar36 = (int *)(CONCAT44(uStack_11c,local_120) + -8);
          do {
            iVar14 = *piVar36;
            cVar6 = '\x01';
            bVar8 = (bool)ExclusiveMonitorPass(piVar36,0x10);
            if (bVar8) {
              *piVar36 = iVar14 + -1;
              cVar6 = ExclusiveMonitorsStatus();
            }
          } while (cVar6 != '\0');
          if (iVar14 < 1) {
            operator_delete(puVar24);
          }
        }
      }
      if ((undefined8 *)(local_f0 + -0x18) != &DAT_025c2b50) {
        piVar36 = (int *)(local_f0 + -8);
        do {
          iVar14 = *piVar36;
          cVar6 = '\x01';
          bVar8 = (bool)ExclusiveMonitorPass(piVar36,0x10);
          if (bVar8) {
            *piVar36 = iVar14 + -1;
            cVar6 = ExclusiveMonitorsStatus();
          }
        } while (cVar6 != '\0');
        if (iVar14 < 1) {
          operator_delete(local_f0 + -0x18);
        }
      }
      goto LAB_01177b28;
    }
                    /* try { // try from 01177a0c to 01277a4b has its CatchHandler @ 01177eb0 */
    LogMsg("Error loading Faction icons");
    puVar24 = (undefined8 *)(local_f0 + -0x18);
    if (puVar24 == &DAT_025c2b50) goto LAB_0117868c;
    piVar36 = (int *)(local_f0 + -8);
    do {
      iVar14 = *piVar36;
      cVar6 = '\x01';
      bVar8 = (bool)ExclusiveMonitorPass(piVar36,0x10);
      if (bVar8) {
        *piVar36 = iVar14 + -1;
        cVar6 = ExclusiveMonitorsStatus();
      }
    } while (cVar6 != '\0');
LAB_01178734:
    if (iVar14 < 1) {
      operator_delete(puVar24);
    }
  }
LAB_0117868c:
  lVar17 = CONCAT44(fStack_b4,local_b8);
  puVar21 = (ulong *)(lVar17 + -0x18);
LAB_01178694:
  if (puVar21 != &DAT_025c2b50) {
                    /* catch() { ... } // from try @ 01178098 with catch @ 011786ec */
    piVar36 = (int *)(lVar17 + -8);
    do {
      iVar14 = *piVar36;
      cVar6 = '\x01';
      bVar8 = (bool)ExclusiveMonitorPass(piVar36,0x10);
      if (bVar8) {
        *piVar36 = iVar14 + -1;
        cVar6 = ExclusiveMonitorsStatus();
      }
    } while (cVar6 != '\0');
    if (iVar14 < 1) {
      operator_delete(puVar21);
                    /* catch() { ... } // from try @ 0117803c with catch @ 01178724 */
    }
  }
  if (*(long *)(lVar7 + 0x28) != local_a8) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
                    /* catch() { ... } // from try @ 0117818c with catch @ 011786b4 */
  return;
}

