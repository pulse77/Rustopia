/* WARNING: Removing unreachable block (ram,0x00a60634) */
/* WARNING: Removing unreachable block (ram,0x00a60764) */
/* WARNING: Removing unreachable block (ram,0x00a60720) */
/* WARNING: Removing unreachable block (ram,0x00a60410) */
/* WARNING: Removing unreachable block (ram,0x00a60240) */
/* WARNING: Removing unreachable block (ram,0x00a5eb6c) */
/* WARNING: Removing unreachable block (ram,0x00a601a0) */
/* WARNING: Removing unreachable block (ram,0x00a603d4) */
/* WARNING: Removing unreachable block (ram,0x00a5ebec) */
/* WARNING: Removing unreachable block (ram,0x00a60180) */
/* WARNING: Removing unreachable block (ram,0x00a601fc) */
/* WARNING: Removing unreachable block (ram,0x00a606e0) */
/* WARNING: Removing unreachable block (ram,0x00a60700) */
/* WARNING: Removing unreachable block (ram,0x00a606c0) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* WorldRenderer::PickVisualOnTheFly(Tile*, bool) */

uint __thiscall WorldRenderer::PickVisualOnTheFly(WorldRenderer *this,Tile *param_1,bool param_2)

{
  long *plVar1;
  Tile TVar2;
  int iVar3;
  char cVar4;
  bool bVar5;
  ushort uVar6;
  long *plVar7;
  long lVar8;
  ushort uVar9;
  short sVar10;
  uint uVar11;
  int iVar12;
  int iVar13;
  uint uVar14;
  uint uVar15;
  long lVar16;
  TileSheetManager *pTVar17;
  SurfaceAnim *pSVar18;
  BaseApp *pBVar19;
  undefined8 *puVar20;
  Tile *pTVar21;
  NetAvatar *pNVar22;
  GameLogicComponent *pGVar23;
  int *piVar24;
  ulong uVar25;
  ulong uVar26;
  ItemInfo *pIVar27;
  uint uVar28;
  TileExtra *this_00;
  long *plVar29;
  float fVar30;
  long local_1a0;
  undefined1 auStack_198 [8];
  long local_190;
  undefined1 auStack_188 [8];
  undefined1 auStack_180 [8];
  long local_178;
  undefined1 auStack_170 [8];
  long local_168;
  undefined1 auStack_160 [8];
  undefined1 auStack_158 [8];
  undefined1 auStack_150 [8];
  long local_148;
  undefined1 auStack_140 [8];
  undefined1 auStack_138 [8];
  long local_130;
  undefined1 auStack_128 [8];
  long local_120;
  undefined1 auStack_118 [8];
  undefined1 auStack_110 [8];
  long local_108;
  undefined1 auStack_100 [8];
  long local_f8;
  undefined1 auStack_f0 [8];
  long local_e8;
  undefined1 auStack_e0 [8];
  long local_d8;
  undefined1 auStack_d0 [8];
  long local_c8;
  undefined1 auStack_c0 [8];
  long local_b8;
  long *local_b0;
  long *plStack_a8;
  undefined1 auStack_98 [8];
  long local_90;
  long *local_88;
  long *plStack_80;
  long local_68;

  lVar8 = ___stack_chk_guard;
  local_68 = ___stack_chk_guard;
  if (param_1 == (Tile *)0x0) {
    uVar28 = 0;
    goto LAB_00a60598;
  }
  lVar16 = GetItemInfoManager();
  if (param_2) {
    pIVar27 = (ItemInfo *)(*(long *)(lVar16 + 8) + (ulong)*(ushort *)(param_1 + 6) * 0x198);
    pTVar17 = (TileSheetManager *)GetTileSheetManager();
    pSVar18 = (SurfaceAnim *)
              TileSheetManager::GetTileSheetByID(pTVar17,*(ushort *)(param_1 + 6),false);
    pTVar21 = param_1 + 0x10;
  }
  else {
    uVar28 = Tile::GetItemID(param_1);
    pIVar27 = (ItemInfo *)(*(long *)(lVar16 + 8) + (ulong)(uVar28 & 0xffff) * 0x198);
    pTVar17 = (TileSheetManager *)GetTileSheetManager();
    uVar9 = Tile::GetItemID(param_1);
    pSVar18 = (SurfaceAnim *)TileSheetManager::GetTileSheetByID(pTVar17,uVar9,false);
    pTVar21 = param_1 + 0xe;
  }
  iVar12 = *(int *)(pIVar27 + 0x34);
  uVar28 = (uint)*(ushort *)pTVar21;
  switch(iVar12) {
  case 1:
  case 4:
  case 9:
    iVar12 = *(int *)(pIVar27 + 0x34);
    uVar28 = (*(uint *)(pIVar27 + 0x30) >> 8 & 0xff) * *(int *)(pSVar18 + 0x5c) +
             (*(uint *)(pIVar27 + 0x30) & 0xff);
    break;
  case 2:
  case 5:
    iVar12 = *(int *)(pIVar27 + 0x34);
    uVar28 = (uVar28 & 7) + (*(uint *)(pIVar27 + 0x30) & 0xff) +
             ((uint)(*(ushort *)pTVar21 >> 3) + (*(uint *)(pIVar27 + 0x30) >> 8 & 0xff)) *
             *(int *)(pSVar18 + 0x5c);
    break;
  case 3:
  case 7:
  case 8:
    iVar12 = *(int *)(pIVar27 + 0x34);
    uVar28 = uVar28 + (*(uint *)(pIVar27 + 0x30) & 0xff) +
             (*(uint *)(pIVar27 + 0x30) >> 8 & 0xff) * *(int *)(pSVar18 + 0x5c);
    break;
  case 6:
    iVar12 = *(int *)(pIVar27 + 0x34);
    uVar28 = (*(uint *)(pIVar27 + 0x30) >> 8 & 0xff) * *(int *)(pSVar18 + 0x5c) +
             (*(uint *)(pIVar27 + 0x30) & 0xff) +
             ((uint)*(ushort *)(param_1 + 0xc) * 0x343fd + 0x29ec3 >> 0x10 & 3);
  }
  if (((iVar12 == 1) && (((byte)pIVar27[0x164] & 1) != 0)) && (((byte)param_1[8] >> 6 & 1) != 0)) {
    FUN_010edbf8(&local_90,&DAT_01125369,auStack_98);
    StringTokenize((string *)(pIVar27 + 0x168),(string *)&local_90);
                    /* try { // try from 00a5ea4c to 00b5ecff has its CatchHandler @ 00a6585c */
    if ((undefined8 *)(local_90 + -0x18) != &DAT_016128d0) {
      piVar24 = (int *)(local_90 + -8);
      do {
        iVar12 = *piVar24;
        cVar4 = '\x01';
        bVar5 = (bool)ExclusiveMonitorPass(piVar24,0x10);
        if (bVar5) {
          *piVar24 = iVar12 + -1;
          cVar4 = ExclusiveMonitorsStatus();
        }
      } while (cVar4 != '\0');
      if (iVar12 < 1) {
        operator_delete((undefined8 *)(local_90 + -0x18));
      }
    }
    lVar16 = (long)plStack_80 - (long)local_88 >> 3;
    plVar1 = local_88;
    plVar29 = plStack_80;
    if (lVar16 != 0) {
      uVar15 = (int)lVar16 - 1;
      uVar14 = uVar15 * 2 - 1;
      if ((*(uint *)(pIVar27 + 0x164) & 2) == 0) {
        uVar14 = uVar15;
      }
      pBVar19 = (BaseApp *)GetBaseApp();
      BaseApp::GetActiveTimingSystem(pBVar19);
      uVar11 = GetTick();
      plVar1 = local_88;
      uVar15 = 0;
      if (*(uint *)(pIVar27 + 0xc4) != 0) {
        uVar15 = uVar11 / *(uint *)(pIVar27 + 0xc4);
      }
      uVar11 = 0;
      if (uVar14 != 0) {
        uVar11 = uVar15 / uVar14;
      }
      lVar16 = (long)plStack_80 - (long)local_88 >> 3;
      uVar15 = uVar15 - uVar11 * uVar14;
      uVar26 = (ulong)uVar15;
      uVar25 = lVar16 - 1;
      if (uVar25 <= uVar26) {
        iVar12 = 0;
        if (uVar25 != 0) {
          iVar12 = (int)(uVar26 / uVar25);
        }
        uVar26 = (ulong)(((int)lVar16 + -3) - (uVar15 - iVar12 * (int)uVar25));
      }
      FUN_010edbf8(&local_b8,&DAT_0111d3d6,auStack_c0);
      StringTokenize((string *)(plVar1 + uVar26),(string *)&local_b8);
      if ((undefined8 *)(local_b8 + -0x18) != &DAT_016128d0) {
        piVar24 = (int *)(local_b8 + -8);
        do {
          iVar12 = *piVar24;
          cVar4 = '\x01';
          bVar5 = (bool)ExclusiveMonitorPass(piVar24,0x10);
          if (bVar5) {
            *piVar24 = iVar12 + -1;
            cVar4 = ExclusiveMonitorsStatus();
          }
        } while (cVar4 != '\0');
        if (iVar12 < 1) {
          operator_delete((undefined8 *)(local_b8 + -0x18));
        }
      }
      plVar1 = local_b0;
      plVar7 = plVar1;
      if (1 < (ulong)((long)plStack_a8 - (long)local_b0 >> 3)) {
        iVar12 = atoi((char *)*local_b0);
        iVar13 = atoi((char *)plVar1[1]);
        uVar28 = iVar12 + *(int *)(pSVar18 + 0x5c) * iVar13;
      }
      for (; plVar1 != plStack_a8; plVar1 = plVar1 + 1) {
        puVar20 = (undefined8 *)(*plVar1 + -0x18);
        if (puVar20 != &DAT_016128d0) {
          piVar24 = (int *)(*plVar1 + -8);
          do {
            iVar12 = *piVar24;
            cVar4 = '\x01';
            bVar5 = (bool)ExclusiveMonitorPass(piVar24,0x10);
            if (bVar5) {
              *piVar24 = iVar12 + -1;
              cVar4 = ExclusiveMonitorsStatus();
            }
          } while (cVar4 != '\0');
          if (iVar12 < 1) {
            operator_delete(puVar20);
          }
        }
        plVar7 = local_b0;
      }
      plVar1 = local_88;
      plVar29 = plStack_80;
      if (plVar7 != (long *)0x0) {
        operator_delete(plVar7);
        plVar1 = local_88;
        plVar29 = plStack_80;
      }
    }
    for (; plVar1 != plVar29; plVar1 = plVar1 + 1) {
      puVar20 = (undefined8 *)(*plVar1 + -0x18);
      if (puVar20 != &DAT_016128d0) {
        piVar24 = (int *)(*plVar1 + -8);
        do {
          iVar12 = *piVar24;
          cVar4 = '\x01';
          bVar5 = (bool)ExclusiveMonitorPass(piVar24,0x10);
          if (bVar5) {
            *piVar24 = iVar12 + -1;
            cVar4 = ExclusiveMonitorsStatus();
          }
        } while (cVar4 != '\0');
        if (iVar12 < 1) {
          operator_delete(puVar20);
        }
      }
      plStack_80 = local_88;
    }
    if (plStack_80 != (long *)0x0) {
      operator_delete(plStack_80);
    }
    iVar12 = *(int *)(pIVar27 + 0x34);
  }
  if ((iVar12 != 9) && (iVar12 != 4)) {
LAB_00a5ee64:
    if (!param_2) goto LAB_00a5ee70;
LAB_00a5f6dc:
    if (*(short *)(param_1 + 6) != 0) {
      lVar16 = GetItemInfoManager();
      uVar9 = *(ushort *)(param_1 + 6);
      uVar25 = (ulong)uVar9;
      lVar16 = *(long *)(lVar16 + 8);
      pIVar27 = (ItemInfo *)(lVar16 + uVar25 * 0x198);
      if (uVar9 == 0x1d22) {
        TVar2 = param_1[9];
        uVar14 = uVar28 + 0x40;
LAB_00a5f744:
        if (((byte)TVar2 & 1) == 0) {
          uVar14 = uVar28;
        }
      }
      else if (uVar9 == 0x1a0c) {
        uVar14 = ((byte)param_1[10] >> 1 & 1) + uVar28;
      }
      else {
        uVar14 = uVar28;
        if (uVar9 == 0xde4) {
          TVar2 = param_1[9];
          uVar14 = uVar28 + 0x20;
          goto LAB_00a5f744;
        }
      }
      uVar28 = uVar14;
      if (pIVar27 == (ItemInfo *)0x0) {
        pIVar27 = (ItemInfo *)0x0;
        goto switchD_00a5f478_caseD_4;
      }
      iVar12 = *(int *)(lVar16 + uVar25 * 0x198 + 4);
      if (iVar12 == 0x1c) {
        if (*(int *)(this + 0x114) != -1) {
          uVar9 = *(ushort *)(param_1 + 10);
          pGVar23 = (GameLogicComponent *)GetGameLogic();
          lVar16 = GameLogicComponent::GetTileMap(pGVar23);
          iVar12 = *(int *)(lVar16 + 8);
          uVar6 = uVar9 >> 9;
          iVar13 = 0;
          if (iVar12 != 0) {
            iVar13 = *(int *)(this + 0x110) / iVar12;
          }
          if (iVar13 / 0xe <= (int)(uVar6 / 7)) {
            uVar28 = uVar9 & 0xff;
            iVar3 = 0;
            if (iVar12 != 0) {
              iVar3 = *(int *)(this + 0x10c) / iVar12;
            }
            uVar28 = ((int)uVar28 <= *(int *)(this + 0x10c) - iVar3 * iVar12 &&
                     (*(int *)(this + 0x110) - iVar13 * iVar12 <= (int)uVar28 &&
                     (int)(uVar6 / 7) <= iVar3 / 0xe)) + uVar14;
          }
        }
        goto switchD_00a5f478_caseD_4;
      }
      if (iVar12 != 0x17) {
        if (iVar12 == 0x16) {
          if (param_1[0x54] != (Tile)0x0) {
            param_1[0x54] = (Tile)0x0;
            if (*(int *)(lVar16 + uVar25 * 0x198 + 0x34) == 5) {
              if (((byte)param_1[9] & 1) == 0) {
                Tile::SetFlag(param_1,0x100);
              }
              pGVar23 = (GameLogicComponent *)GetGameLogic();
              Tile::GetPosInWorldCoordinates();
              FUN_010f1568(&local_190,lVar16 + uVar25 * 0x198 + 0xb8);
              GameLogicComponent::PlayPositioned(pGVar23,auStack_188,&local_190);
              if ((undefined8 *)(local_190 + -0x18) != &DAT_016128d0) {
                piVar24 = (int *)(local_190 + -8);
                do {
                  iVar12 = *piVar24;
                  cVar4 = '\x01';
                  bVar5 = (bool)ExclusiveMonitorPass(piVar24,0x10);
                  if (bVar5) {
                    *piVar24 = iVar12 + -1;
                    cVar4 = ExclusiveMonitorsStatus();
                  }
                } while (cVar4 != '\0');
                if (iVar12 < 1) {
                  operator_delete((undefined8 *)(local_190 + -0x18));
                }
              }
            }
            else {
              uVar15 = *(uint *)(param_1 + 0x50);
              pBVar19 = (BaseApp *)GetBaseApp();
              BaseApp::GetActiveTimingSystem(pBVar19);
              uVar11 = GetTick();
              if (uVar15 <= uVar11) {
                pGVar23 = (GameLogicComponent *)GetGameLogic();
                Tile::GetPosInWorldCoordinates();
                FUN_010f1568(&local_1a0,lVar16 + uVar25 * 0x198 + 0xb8);
                GameLogicComponent::PlayPositioned(pGVar23,auStack_198,&local_1a0);
                if ((undefined8 *)(local_1a0 + -0x18) != &DAT_016128d0) {
                  piVar24 = (int *)(local_1a0 + -8);
                  do {
                    iVar12 = *piVar24;
                    cVar4 = '\x01';
                    bVar5 = (bool)ExclusiveMonitorPass(piVar24,0x10);
                    if (bVar5) {
                      *piVar24 = iVar12 + -1;
                      cVar4 = ExclusiveMonitorsStatus();
                    }
                  } while (cVar4 != '\0');
                  if (iVar12 < 1) {
                    operator_delete((undefined8 *)(local_1a0 + -0x18));
                  }
                }
              }
              Tile::SetBGEffectTimer(param_1,*(int *)(lVar16 + uVar25 * 0x198 + 0xc4));
            }
          }
          uVar15 = *(uint *)(param_1 + 0x50);
          pBVar19 = (BaseApp *)GetBaseApp();
          BaseApp::GetActiveTimingSystem(pBVar19);
          uVar11 = GetTick();
                    /* try { // try from 00a5fa3c to 00b5fa9f has its CatchHandler @ 00a5c224 */
          if ((uVar11 < uVar15) || (((byte)param_1[9] & 1) != 0)) {
            if (*(int *)(lVar16 + uVar25 * 0x198 + 0x34) == 5) {
              uVar28 = *(uint *)(lVar16 + uVar25 * 0x198 + 0xc4);
            }
            else {
              uVar28 = uVar14 + 1;
            }
          }
        }
        goto switchD_00a5f478_caseD_4;
      }
      if (((byte)param_1[9] & 1) == 0) goto switchD_00a5f478_caseD_4;
      uVar11 = GetTick(0);
      uVar28 = *(uint *)(lVar16 + uVar25 * 0x198 + 0xc4);
      uVar15 = 0;
      if (uVar28 != 0) {
        uVar15 = uVar11 / uVar28;
      }
      if ((uVar15 & 1) != 0) {
        uVar28 = uVar14 + 1;
        goto switchD_00a5f478_caseD_4;
      }
      goto LAB_00a60154;
    }
    pIVar27 = (ItemInfo *)0x0;
    goto switchD_00a5f478_caseD_4;
  }
  pTVar21 = (Tile *)WorldTileMap::GetTileSafe
                              ((WorldTileMap *)(*(long *)(this + 8) + 0x10),
                               *(ushort *)(param_1 + 10) & 0xff,
                               (byte)(*(ushort *)(param_1 + 10) >> 8) + 1);
  if ((pTVar21 != (Tile *)0x0) &&
     ((uVar25 = Tile::IsCollidable(pTVar21,0,*(World **)(this + 8),false), (uVar25 & 1) != 0 &&
      (uVar14 = Tile::IsDeadly(pTVar21), (uVar14 & 1) == 0)))) {
    uVar28 = uVar28 + 3;
    goto LAB_00a5ee64;
  }
  pTVar21 = (Tile *)WorldTileMap::GetTileSafe
                              ((WorldTileMap *)(*(long *)(this + 8) + 0x10),
                               *(ushort *)(param_1 + 10) & 0xff,
                               (byte)(*(ushort *)(param_1 + 10) >> 8) - 1);
  if (((pTVar21 != (Tile *)0x0) &&
      (uVar25 = Tile::IsCollidable(pTVar21,0,*(World **)(this + 8),true), (uVar25 & 1) != 0)) &&
     (uVar14 = Tile::IsDeadly(pTVar21), (uVar14 & 1) == 0)) {
    uVar28 = uVar28 + 1;
    goto LAB_00a5ee64;
  }
  pTVar21 = (Tile *)WorldTileMap::GetTileSafe
                              ((WorldTileMap *)(*(long *)(this + 8) + 0x10),
                               (*(ushort *)(param_1 + 10) & 0xff) - 1,
                               (uint)(*(ushort *)(param_1 + 10) >> 8));
                    /* try { // try from 00a5ed00 to 00b5ed77 has its CatchHandler @ 00a5c224 */
  if (((pTVar21 != (Tile *)0x0) &&
      (uVar25 = Tile::IsCollidable(pTVar21,0,*(World **)(this + 8),true), (uVar25 & 1) != 0)) &&
     (uVar25 = Tile::IsDeadly(pTVar21), (uVar25 & 1) == 0)) goto LAB_00a5ee64;
  pTVar21 = (Tile *)WorldTileMap::GetTileSafe
                              ((WorldTileMap *)(*(long *)(this + 8) + 0x10),
                               (*(ushort *)(param_1 + 10) & 0xff) + 1,
                               (uint)(*(ushort *)(param_1 + 10) >> 8));
  if (((pTVar21 != (Tile *)0x0) &&
      (uVar25 = Tile::IsCollidable(pTVar21,0,*(World **)(this + 8),true), (uVar25 & 1) != 0)) &&
     (uVar14 = Tile::IsDeadly(pTVar21), (uVar14 & 1) == 0)) {
    uVar28 = uVar28 + 2;
    goto LAB_00a5ee64;
  }
                    /* try { // try from 00a5ed78 to 00b5ef63 has its CatchHandler @ 00a6585c */
  if (param_2) {
    lVar16 = WorldTileMap::GetTileSafe
                       ((WorldTileMap *)(*(long *)(this + 8) + 0x10),
                        *(ushort *)(param_1 + 10) & 0xff,(byte)(*(ushort *)(param_1 + 10) >> 8) + 1)
    ;
    if ((lVar16 == 0) || (*(short *)(lVar16 + 6) == 0)) {
      lVar16 = WorldTileMap::GetTileSafe
                         ((WorldTileMap *)(*(long *)(this + 8) + 0x10),
                          *(ushort *)(param_1 + 10) & 0xff,
                          (byte)(*(ushort *)(param_1 + 10) >> 8) - 1);
      if ((lVar16 == 0) || (*(short *)(lVar16 + 6) == 0)) {
        lVar16 = WorldTileMap::GetTileSafe
                           ((WorldTileMap *)(*(long *)(this + 8) + 0x10),
                            (*(ushort *)(param_1 + 10) & 0xff) - 1,
                            (uint)(*(ushort *)(param_1 + 10) >> 8));
        if ((lVar16 == 0) || (*(short *)(lVar16 + 6) == 0)) {
          lVar16 = WorldTileMap::GetTileSafe
                             ((WorldTileMap *)(*(long *)(this + 8) + 0x10),
                              (*(ushort *)(param_1 + 10) & 0xff) + 1,
                              (uint)(*(ushort *)(param_1 + 10) >> 8));
          if ((lVar16 == 0) || (*(short *)(lVar16 + 6) == 0)) {
            uVar28 = uVar28 + 4;
          }
          else {
            uVar28 = uVar28 + 2;
          }
        }
      }
      else {
        uVar28 = uVar28 + 1;
      }
    }
    else {
      uVar28 = uVar28 + 3;
    }
    goto LAB_00a5f6dc;
  }
  if (*(int *)(pIVar27 + 0x34) == 4) {
    uVar28 = uVar28 + 4;
  }
  else {
    uVar28 = uVar28 + 3;
  }
LAB_00a5ee70:
  iVar12 = *(int *)pIVar27;
  if (iVar12 == 0xe02) {
    pTVar21 = (Tile *)WorldTileMap::GetTileSafe
                                ((WorldTileMap *)(*(long *)(this + 8) + 0x10),
                                 (*(ushort *)(param_1 + 10) & 0xff) - 1,
                                 (uint)(*(ushort *)(param_1 + 10) >> 8));
    if ((pTVar21 == (Tile *)0x0) || (uVar25 = Tile::IsCollidable(pTVar21), (uVar25 & 1) == 0)) {
      Tile::RemoveFlag(param_1,0x20);
    }
    else {
      Tile::SetFlag(param_1,0x20);
      pTVar21 = (Tile *)WorldTileMap::GetTileSafe
                                  ((WorldTileMap *)(*(long *)(this + 8) + 0x10),
                                   (*(ushort *)(param_1 + 10) & 0xff) + 1,
                                   (uint)(*(ushort *)(param_1 + 10) >> 8));
      if (pTVar21 != (Tile *)0x0) {
        uVar14 = Tile::IsCollidable(pTVar21);
        uVar28 = (uVar14 & 1) + uVar28;
      }
    }
    iVar12 = *(int *)pIVar27;
  }
  if (iVar12 == 0x125c) {
    pTVar21 = (Tile *)WorldTileMap::GetTileSafe
                                ((WorldTileMap *)(*(long *)(this + 8) + 0x10),
                                 (*(ushort *)(param_1 + 10) & 0xff) - 1,
                                 (uint)(*(ushort *)(param_1 + 10) >> 8));
    if ((pTVar21 == (Tile *)0x0) || (uVar25 = Tile::IsCollidable(pTVar21), (uVar25 & 1) == 0)) {
      Tile::RemoveFlag(param_1,0x20);
    }
    else {
      Tile::SetFlag(param_1,0x20);
    }
    pGVar23 = (GameLogicComponent *)GetGameLogic();
    lVar16 = GameLogicComponent::GetLocalPlayer(pGVar23);
    if (lVar16 != 0) {
      pGVar23 = (GameLogicComponent *)GetGameLogic();
      lVar16 = GameLogicComponent::GetLocalPlayer(pGVar23);
      uVar25 = PlayerAdventure::HasItemID((PlayerAdventure *)(lVar16 + 0x298),0x69e);
      if ((uVar25 & 1) != 0) {
                    /* try { // try from 00a5ef64 to 00b5ef77 has its CatchHandler @ 00a65ce8 */
        uVar28 = *(int *)(pSVar18 + 0x5c) + uVar28;
      }
    }
  }
  iVar12 = *(int *)(pIVar27 + 0x3c);
                    /* try { // try from 00a5ef78 to 00b5ef87 has its CatchHandler @ 00a65cec */
  if ((iVar12 == 3) || (iVar12 == 6)) {
LAB_00a5efc0:
    pGVar23 = (GameLogicComponent *)GetGameLogic();
                    /* try { // try from 00a5efc4 to 00b5f18b has its CatchHandler @ 00a6585c */
    lVar16 = GameLogicComponent::GetLocalPlayer(pGVar23);
    if (lVar16 != 0) {
      pGVar23 = (GameLogicComponent *)GetGameLogic();
      lVar16 = GameLogicComponent::GetLocalPlayer(pGVar23);
      if (((*(char *)(lVar16 + 0x25c) == '\0') && (*(int *)pIVar27 - 0x12e2U < 5)) &&
         ((1 << (ulong)(*(int *)pIVar27 - 0x12e2U & 0x1f) & 0x15U) != 0)) {
        uVar28 = uVar28 + 0x10;
      }
    }
    if (param_1[0x4c] != (Tile)0x0) {
      param_1[0x4c] = (Tile)0x0;
      uVar14 = *(uint *)(param_1 + 0x3c);
      pBVar19 = (BaseApp *)GetBaseApp();
      BaseApp::GetActiveTimingSystem(pBVar19);
      uVar15 = GetTick();
      if (uVar14 <= uVar15) {
        lVar16 = GetItemInfoManager();
        uVar14 = Tile::GetItemID(param_1);
        FUN_010f1568(&local_c8,*(long *)(lVar16 + 8) + (ulong)(uVar14 & 0xffff) * 0x198 + 0xb8);
        if (*(long *)(local_c8 + -0x18) == 0) {
          pGVar23 = (GameLogicComponent *)GetGameLogic();
          Tile::GetPosInWorldCoordinates();
          FUN_010edbf8(&local_e8,"audio/gate_open.wav",auStack_f0);
          GameLogicComponent::PlayPositioned(pGVar23,auStack_e0,&local_e8);
          puVar20 = (undefined8 *)(local_e8 + -0x18);
          if (puVar20 != &DAT_016128d0) {
            piVar24 = (int *)(local_e8 + -8);
            do {
              iVar12 = *piVar24;
              cVar4 = '\x01';
              bVar5 = (bool)ExclusiveMonitorPass(piVar24,0x10);
              if (bVar5) {
                *piVar24 = iVar12 + -1;
                cVar4 = ExclusiveMonitorsStatus();
              }
            } while (cVar4 != '\0');
            goto LAB_00a6024c;
          }
        }
        else {
          pGVar23 = (GameLogicComponent *)GetGameLogic();
          Tile::GetPosInWorldCoordinates();
          FUN_010f1568(&local_d8,&local_c8);
          GameLogicComponent::PlayPositioned(pGVar23,auStack_d0,&local_d8);
          puVar20 = (undefined8 *)(local_d8 + -0x18);
          if (puVar20 != &DAT_016128d0) {
            piVar24 = (int *)(local_d8 + -8);
            do {
              iVar12 = *piVar24;
              cVar4 = '\x01';
              bVar5 = (bool)ExclusiveMonitorPass(piVar24,0x10);
              if (bVar5) {
                *piVar24 = iVar12 + -1;
                cVar4 = ExclusiveMonitorsStatus();
              }
            } while (cVar4 != '\0');
LAB_00a6024c:
            if (iVar12 < 1) {
              operator_delete(puVar20);
            }
          }
        }
        if ((undefined8 *)(local_c8 + -0x18) != &DAT_016128d0) {
          piVar24 = (int *)(local_c8 + -8);
          do {
            iVar12 = *piVar24;
            cVar4 = '\x01';
            bVar5 = (bool)ExclusiveMonitorPass(piVar24,0x10);
            if (bVar5) {
              *piVar24 = iVar12 + -1;
              cVar4 = ExclusiveMonitorsStatus();
            }
          } while (cVar4 != '\0');
          if (iVar12 < 1) {
            operator_delete((undefined8 *)(local_c8 + -0x18));
          }
        }
      }
      Tile::SetEffectTimer(param_1,200);
    }
    uVar14 = *(uint *)(param_1 + 0x3c);
    pBVar19 = (BaseApp *)GetBaseApp();
    BaseApp::GetActiveTimingSystem(pBVar19);
    uVar15 = GetTick();
    if (uVar15 < uVar14) {
      uVar28 = uVar28 + 1;
    }
    else {
      uVar25 = Tile::DidEffectJustEnd(param_1);
      if ((uVar25 & 1) != 0) {
        lVar16 = GetItemInfoManager();
        uVar14 = Tile::GetItemID(param_1);
                    /* try { // try from 00a5f18c to 00b5f1ef has its CatchHandler @ 00a5c224 */
        FUN_010f1568(&local_f8,*(long *)(lVar16 + 8) + (ulong)(uVar14 & 0xffff) * 0x198 + 0xb8);
        if (*(long *)(local_f8 + -0x18) == 0) {
          pGVar23 = (GameLogicComponent *)GetGameLogic();
          Tile::GetPosInWorldCoordinates();
          FUN_010edbf8(&local_108,"audio/gate_close.wav",auStack_110);
          GameLogicComponent::PlayPositioned(pGVar23,auStack_100,&local_108);
                    /* try { // try from 00a5f1f0 to 00b5f2c3 has its CatchHandler @ 00a6585c */
          if ((undefined8 *)(local_108 + -0x18) != &DAT_016128d0) {
            piVar24 = (int *)(local_108 + -8);
            do {
              iVar12 = *piVar24;
              cVar4 = '\x01';
              bVar5 = (bool)ExclusiveMonitorPass(piVar24,0x10);
              if (bVar5) {
                *piVar24 = iVar12 + -1;
                cVar4 = ExclusiveMonitorsStatus();
              }
            } while (cVar4 != '\0');
            if (iVar12 < 1) {
              operator_delete((undefined8 *)(local_108 + -0x18));
            }
          }
        }
        if ((undefined8 *)(local_f8 + -0x18) != &DAT_016128d0) {
          piVar24 = (int *)(local_f8 + -8);
          do {
            iVar12 = *piVar24;
            cVar4 = '\x01';
            bVar5 = (bool)ExclusiveMonitorPass(piVar24,0x10);
            if (bVar5) {
              *piVar24 = iVar12 + -1;
              cVar4 = ExclusiveMonitorsStatus();
            }
          } while (cVar4 != '\0');
          if (iVar12 < 1) {
            operator_delete((undefined8 *)(local_f8 + -0x18));
          }
        }
      }
    }
  }
  else {
                    /* try { // try from 00a5ef88 to 00b5ef9b has its CatchHandler @ 00a65cf4 */
    uVar14 = *(int *)pIVar27 - 0x12e2;
    if (((uVar14 < 5) && ((1 << (ulong)(uVar14 & 0x1f) & 0x15U) != 0)) ||
       ((*(int *)pIVar27 == 0x125a || (iVar12 == 0xb)))) goto LAB_00a5efc0;
  }
  sVar10 = Tile::GetItemID(param_1);
  if ((sVar10 == 0xcd0) && (uVar25 = Tile::DidEffectJustEnd(param_1), (uVar25 & 1) != 0)) {
    Tile::ToggleFlag(param_1,0x20);
  }
  sVar10 = Tile::GetItemID(param_1);
  uVar14 = uVar28;
  if ((sVar10 == 0x122e) && (((byte)param_1[8] >> 6 & 1) != 0)) {
    uVar15 = uVar28 + 1;
                    /* try { // try from 00a5f2e8 to 00b5f2fb has its CatchHandler @ 00a65d58 */
    uVar14 = uVar15;
    if (*(TileExtra **)(param_1 + 0x28) != (TileExtra *)0x0) {
      uVar11 = TileExtra::GetGrowth(*(TileExtra **)(param_1 + 0x28));
      if (uVar11 < 0xe10) {
        if (*(TileExtra **)(param_1 + 0x28) != (TileExtra *)0x0) {
          iVar12 = TileExtra::GetGrowth(*(TileExtra **)(param_1 + 0x28));
          iVar13 = RandomRange(0,100);
          uVar14 = uVar28 + 2;
          if (iVar12 / 0x24 <= iVar13) {
            uVar14 = uVar15;
          }
        }
      }
      else {
        uVar14 = uVar28 + 2;
      }
    }
  }
  sVar10 = Tile::GetItemID(param_1);
  if (sVar10 == 0xeba) {
    uVar14 = (*(ushort *)(param_1 + 8) >> 6 & 1) + uVar14;
    uVar25 = Tile::DidEffectJustEnd(param_1);
    if ((uVar25 & 1) != 0) {
      Tile::RemoveFlag(param_1,0x40);
    }
  }
  sVar10 = Tile::GetItemID(param_1);
  uVar28 = uVar14;
  if (sVar10 == 0x1eba) {
                    /* try { // try from 00a5f2c4 to 00b5f2d7 has its CatchHandler @ 00a65d4c */
    uVar9 = *(ushort *)(param_1 + 8);
    if ((uVar9 >> 8 & 1) == 0) {
      uVar28 = uVar14 + 2;
                    /* try { // try from 00a5f2d8 to 00b5f2e7 has its CatchHandler @ 00a65d50 */
      if ((uVar9 & 0x200) == 0) {
        uVar28 = uVar14;
      }
    }
    else if ((uVar9 & 0x200) == 0) {
      uVar28 = uVar14 + 1;
    }
    else {
      uVar28 = uVar14 + 3;
    }
  }
  if ((*(int *)(pIVar27 + 4) == 0x67) && (*(long *)(param_1 + 0x28) != 0)) {
                    /* try { // try from 00a5f328 to 00b5f42f has its CatchHandler @ 00a6585c */
    uVar28 = *(byte *)(*(long *)(param_1 + 0x28) + 0x38) + uVar28;
  }
  sVar10 = Tile::GetItemID(param_1);
  if (sVar10 == 0x1ce2) {
    uVar28 = (*(ushort *)(param_1 + 8) >> 6 & 1) + uVar28;
  }
  sVar10 = Tile::GetItemID(param_1);
  if (sVar10 == 0xeb8) {
    uVar28 = (*(ushort *)(param_1 + 8) >> 6 & 1) + uVar28;
  }
  sVar10 = Tile::GetItemID(param_1);
  if (sVar10 == 0xcd2) {
    uVar14 = *(uint *)(param_1 + 0x3c);
    pBVar19 = (BaseApp *)GetBaseApp();
    BaseApp::GetActiveTimingSystem(pBVar19);
    uVar15 = GetTick();
    if (uVar15 < uVar14) {
      uVar28 = uVar28 + 1;
    }
  }
  sVar10 = Tile::GetItemID(param_1);
  uVar14 = uVar28;
  if ((sVar10 == 0xdec) && (uVar14 = uVar28 + 0x20, ((byte)param_1[8] & 0x40) == 0)) {
    uVar14 = uVar28;
  }
  sVar10 = Tile::GetItemID(param_1);
  if (sVar10 == 0x1260) {
    pGVar23 = (GameLogicComponent *)GetGameLogic();
    lVar16 = GameLogicComponent::GetLocalPlayer(pGVar23);
    if (lVar16 != 0) {
      pGVar23 = (GameLogicComponent *)GetGameLogic();
      lVar16 = GameLogicComponent::GetLocalPlayer(pGVar23);
      if (*(char *)(lVar16 + 0x2c8) != '\0') {
        uVar25 = GetTick(0);
        uVar14 = uVar14 + ((uint)((uVar25 & 0xffffffff) / 100) & 1) + 1;
      }
    }
  }
  sVar10 = Tile::GetItemID(param_1);
                    /* try { // try from 00a5f430 to 00b5f46f has its CatchHandler @ 00a5c224 */
  if (sVar10 == 0x1264) {
    pGVar23 = (GameLogicComponent *)GetGameLogic();
    lVar16 = GameLogicComponent::GetLocalPlayer(pGVar23);
    if (lVar16 != 0) {
      pGVar23 = (GameLogicComponent *)GetGameLogic();
      lVar16 = GameLogicComponent::GetLocalPlayer(pGVar23);
      uVar14 = *(byte *)(lVar16 + 0x2c9) + uVar14;
    }
  }
  iVar12 = *(int *)(pIVar27 + 4);
  uVar28 = uVar14;
  if (iVar12 < 0x3e) {
                    /* try { // try from 00a5f470 to 00b5fa3b has its CatchHandler @ 00a6585c */
    switch(iVar12) {
    case 3:
      pGVar23 = (GameLogicComponent *)GetGameLogic();
      lVar16 = GameLogicComponent::GetLocalPlayer(pGVar23);
      if ((lVar16 == 0) || (*(long *)(param_1 + 0x28) == 0)) {
LAB_00a60394:
        uVar14 = uVar14 + 2;
      }
      else {
        iVar12 = *(int *)(*(long *)(param_1 + 0x28) + 0xc);
        pGVar23 = (GameLogicComponent *)GetGameLogic();
        lVar16 = GameLogicComponent::GetLocalPlayer(pGVar23);
        if (iVar12 == *(int *)(lVar16 + 0x184)) {
          uVar14 = uVar14 + 3;
        }
        else {
          this_00 = *(TileExtra **)(param_1 + 0x28);
          pGVar23 = (GameLogicComponent *)GetGameLogic();
          lVar16 = GameLogicComponent::GetLocalPlayer(pGVar23);
          uVar25 = TileExtra::HasKeyToLock(this_00,*(int *)(lVar16 + 0x184),(Tile *)0x0);
          if ((uVar25 & 1) == 0) goto LAB_00a60394;
          uVar14 = uVar14 + 1;
        }
      }
      sVar10 = Tile::GetItemID(param_1);
      uVar28 = uVar14;
      if ((sVar10 == 0x1382) && (*(long *)(param_1 + 0x28) != 0)) {
        TVar2 = *(Tile *)(*(long *)(param_1 + 0x28) + 9);
        goto LAB_00a603bc;
      }
      break;
    case 7:
    case 0x18:
switchD_00a5f478_caseD_7:
      uVar15 = *(uint *)(param_1 + 0x3c);
      pBVar19 = (BaseApp *)GetBaseApp();
      BaseApp::GetActiveTimingSystem(pBVar19);
      uVar11 = GetTick();
      if (uVar11 < uVar15) {
        lVar16 = GetItemInfoManager();
        if (*(int *)(*(long *)(lVar16 + 8) + (ulong)*(ushort *)(param_1 + 4) * 0x198 + 0x28) == 0x14
           ) goto LAB_00a60154;
        uVar28 = uVar14 + 1;
      }
      break;
    case 0xb:
    case 0x26:
      if (((byte)param_1[8] >> 6 & 1) != 0) {
        Tile::RemoveFlag(param_1,0x40);
        sVar10 = Tile::GetItemID(param_1);
        if ((sVar10 != 0x147e) &&
           ((sVar10 = Tile::GetItemID(param_1), sVar10 != 0x3ce || (*(int *)(this + 0x128) < 7)))) {
          pGVar23 = (GameLogicComponent *)GetGameLogic();
          Tile::GetPosInWorldCoordinates();
          FUN_010f1568(&local_168,pIVar27 + 0xb8);
          GameLogicComponent::PlayPositioned(pGVar23,auStack_160,&local_168);
          if ((undefined8 *)(local_168 + -0x18) != &DAT_016128d0) {
            piVar24 = (int *)(local_168 + -8);
            do {
              iVar12 = *piVar24;
              cVar4 = '\x01';
              bVar5 = (bool)ExclusiveMonitorPass(piVar24,0x10);
              if (bVar5) {
                *piVar24 = iVar12 + -1;
                cVar4 = ExclusiveMonitorsStatus();
              }
            } while (cVar4 != '\0');
            if (iVar12 < 1) {
              operator_delete((undefined8 *)(local_168 + -0x18));
            }
          }
        }
      }
      uVar15 = *(uint *)(param_1 + 0x3c);
      pBVar19 = (BaseApp *)GetBaseApp();
      BaseApp::GetActiveTimingSystem(pBVar19);
      uVar11 = GetTick();
      if (((uVar11 < uVar15) && (uVar28 = uVar14 + 1, *(int *)(pIVar27 + 4) != 0x26)) &&
         (*(int *)(pIVar27 + 0x28) == 4)) {
        uVar25 = GetTick(0);
        if (((uVar25 & 0xffffffff) / 200 & 1) != 0) {
          uVar28 = uVar14 + 2;
        }
      }
      if (*(int *)pIVar27 == 0x147e) {
        uVar14 = *(uint *)(param_1 + 0x3c);
        pBVar19 = (BaseApp *)GetBaseApp();
        BaseApp::GetActiveTimingSystem(pBVar19);
        uVar15 = GetTick();
        if ((uVar14 <= uVar15) && (*(int *)(param_1 + 0x3c) != 0)) {
          *(undefined4 *)(param_1 + 0x3c) = 0;
          pGVar23 = (GameLogicComponent *)GetGameLogic();
          Tile::GetPosInWorldCoordinates();
          FUN_010edbf8(&local_178,"audio/scream.wav",auStack_180);
          GameLogicComponent::PlayPositioned(pGVar23,auStack_170,&local_178);
          if ((undefined8 *)(local_178 + -0x18) != &DAT_016128d0) {
            piVar24 = (int *)(local_178 + -8);
            do {
              iVar12 = *piVar24;
              cVar4 = '\x01';
              bVar5 = (bool)ExclusiveMonitorPass(piVar24,0x10);
              if (bVar5) {
                *piVar24 = iVar12 + -1;
                cVar4 = ExclusiveMonitorsStatus();
              }
            } while (cVar4 != '\0');
            if (iVar12 < 1) {
              operator_delete((undefined8 *)(local_178 + -0x18));
            }
          }
        }
      }
      break;
    case 0xc:
      if (((byte)param_1[8] >> 6 & 1) != 0) {
        sVar10 = Tile::GetItemID(param_1);
        uVar28 = GetTick(0);
        if (sVar10 == 0x111c) {
          uVar28 = uVar28 % 800;
          if (uVar28 < 0x4b) {
LAB_00a6026c:
            uVar28 = uVar14 + 2;
          }
          else if (uVar28 < 0xaf) {
            uVar28 = uVar14 + 3;
          }
          else {
            iVar12 = 1;
            if (uVar28 < 0xfa) {
              iVar12 = 2;
            }
            uVar28 = iVar12 + uVar14;
          }
        }
        else {
          uVar15 = 0;
          if (*(uint *)(pIVar27 + 0xc4) != 0) {
            uVar15 = uVar28 / *(uint *)(pIVar27 + 0xc4);
          }
          if ((uVar15 & 1) == 0) goto LAB_00a6026c;
          uVar28 = uVar14 + 1;
        }
                    /* try { // try from 00a60444 to 00b604bb has its CatchHandler @ 00a5c224 */
        if ((*(long *)(*(long *)(pIVar27 + 0xb8) + -0x18) != 0) &&
           (((byte)param_1[9] >> 1 & 1) == 0)) {
          pGVar23 = (GameLogicComponent *)GetGameLogic();
          lVar16 = GameLogicComponent::GetLocalPlayer(pGVar23);
          if (lVar16 != 0) {
            pGVar23 = (GameLogicComponent *)GetGameLogic();
            pNVar22 = (NetAvatar *)GameLogicComponent::GetLocalPlayer(pGVar23);
            Tile::GetPosInWorldCoordinates();
            fVar30 = (float)NetAvatar::GetDistanceFromWorldPos(pNVar22,auStack_150);
            if (fVar30 < *(float *)(this + 0x108)) {
              *(float *)(this + 0x108) = fVar30;
              FUN_010f16e8(this + 0x100,pIVar27 + 0xb8);
            }
          }
        }
      }
      break;
    case 0x15:
switchD_00a5f478_caseD_15:
                    /* try { // try from 00a604bc to 00b6083f has its CatchHandler @ 00a6585c */
      uVar15 = GetTick(0);
      uVar28 = 0;
      if (*(uint *)(pIVar27 + 0xc4) != 0) {
        uVar28 = uVar15 / *(uint *)(pIVar27 + 0xc4);
      }
      uVar28 = (uVar28 & 1) + uVar14;
      break;
    case 0x1b:
      if (((byte)param_1[8] >> 6 & 1) != 0) {
        uVar15 = GetTick(0);
        uVar28 = 0;
        if (*(uint *)(pIVar27 + 0xc4) != 0) {
          uVar28 = uVar15 / *(uint *)(pIVar27 + 0xc4);
        }
        if ((uVar28 & 1) == 0) goto LAB_00a60154;
        uVar28 = uVar14 + 1;
      }
      break;
    case 0x1f:
    case 0x20:
    case 0x27:
      sVar10 = Tile::GetItemID(param_1);
      if (sVar10 == 0x1262) {
        pGVar23 = (GameLogicComponent *)GetGameLogic();
        lVar16 = GameLogicComponent::GetLocalPlayer(pGVar23);
        if (lVar16 != 0) {
          pGVar23 = (GameLogicComponent *)GetGameLogic();
          lVar16 = GameLogicComponent::GetLocalPlayer(pGVar23);
          cVar4 = *(char *)(lVar16 + 0x2c8);
joined_r0x00a5f8f4:
          if (cVar4 != '\0') {
            uVar28 = ((*(ushort *)(param_1 + 8) >> 6 ^ 0xffffffff) & 1) + uVar14;
            break;
          }
        }
      }
      else {
        sVar10 = Tile::GetItemID(param_1);
        if (sVar10 == 0x1266) {
          pGVar23 = (GameLogicComponent *)GetGameLogic();
          lVar16 = GameLogicComponent::GetLocalPlayer(pGVar23);
          if (lVar16 != 0) {
            pGVar23 = (GameLogicComponent *)GetGameLogic();
            lVar16 = GameLogicComponent::GetLocalPlayer(pGVar23);
            cVar4 = *(char *)(lVar16 + 0x2c9);
            goto joined_r0x00a5f8f4;
          }
        }
        else {
          sVar10 = Tile::GetItemID(param_1);
          if (sVar10 != 0x1288) {
            if (((byte)param_1[8] >> 6 & 1) != 0) {
              if ((*(uint *)(pIVar27 + 0x34) | 4) == 7) {
                iVar12 = *(int *)(pSVar18 + 0x5c);
              }
              else {
                iVar12 = 1;
              }
              uVar14 = iVar12 + uVar14;
              uVar28 = uVar14;
              if (*(int *)(pIVar27 + 0x28) == 4) goto switchD_00a5f478_caseD_15;
            }
            break;
          }
          pGVar23 = (GameLogicComponent *)GetGameLogic();
          lVar16 = GameLogicComponent::GetLocalPlayer(pGVar23);
          if (lVar16 != 0) {
            pGVar23 = (GameLogicComponent *)GetGameLogic();
            lVar16 = GameLogicComponent::GetLocalPlayer(pGVar23);
            cVar4 = *(char *)(lVar16 + 0x2ca);
            goto joined_r0x00a5f8f4;
          }
        }
      }
    case 0x21:
    case 0x2f:
    case 0x30:
switchD_00a5f478_caseD_21:
      uVar28 = (*(ushort *)(param_1 + 8) >> 6 & 1) + uVar14;
      break;
    case 0x24:
      uVar15 = *(uint *)(param_1 + 0x3c);
      pBVar19 = (BaseApp *)GetBaseApp();
      BaseApp::GetActiveTimingSystem(pBVar19);
      uVar11 = GetTick();
      if (uVar11 < uVar15) {
        uVar28 = *(uint *)(param_1 + 0x3c);
        pBVar19 = (BaseApp *)GetBaseApp();
        BaseApp::GetActiveTimingSystem(pBVar19);
        uVar15 = GetTick();
        if (uVar15 < uVar28) {
          iVar12 = *(int *)(param_1 + 0x3c);
          pBVar19 = (BaseApp *)GetBaseApp();
          BaseApp::GetActiveTimingSystem(pBVar19);
          iVar13 = GetTick();
          iVar12 = iVar12 - iVar13;
        }
        else {
          iVar12 = 0;
        }
        uVar15 = DAT_015f8ed8;
        uVar28 = (iVar12 / 400) % 6 + uVar14;
        pBVar19 = (BaseApp *)GetBaseApp();
        BaseApp::GetActiveTimingSystem(pBVar19);
        uVar14 = GetTick();
        if (uVar15 < uVar14) {
          if (((byte)param_1[9] >> 1 & 1) == 0) {
            pGVar23 = (GameLogicComponent *)GetGameLogic();
            Tile::GetPosInWorldCoordinates();
            FUN_010edbf8(&local_130,"audio/dry_tick.wav",auStack_138);
            GameLogicComponent::PlayPositioned(pGVar23,auStack_128,&local_130);
            if ((undefined8 *)(local_130 + -0x18) != &DAT_016128d0) {
              piVar24 = (int *)(local_130 + -8);
              do {
                iVar12 = *piVar24;
                cVar4 = '\x01';
                bVar5 = (bool)ExclusiveMonitorPass(piVar24,0x10);
                if (bVar5) {
                  *piVar24 = iVar12 + -1;
                  cVar4 = ExclusiveMonitorsStatus();
                }
              } while (cVar4 != '\0');
              if (iVar12 < 1) {
                operator_delete((undefined8 *)(local_130 + -0x18));
              }
            }
          }
          pBVar19 = (BaseApp *)GetBaseApp();
          BaseApp::GetActiveTimingSystem(pBVar19);
          iVar12 = GetTick();
          DAT_015f8ed8 = iVar12 + 400;
        }
      }
      else {
                    /* try { // try from 00a5ffb8 to 00b5fffb has its CatchHandler @ 00a5c224 */
        if (((*(long *)(param_1 + 0x28) != 0) &&
            (uVar28 = *(byte *)(*(long *)(param_1 + 0x28) + 0x30) + uVar14,
            ((byte)param_1[8] >> 6 & 1) != 0)) &&
           (Tile::RemoveFlag(param_1,0x40), ((byte)param_1[9] >> 1 & 1) == 0)) {
          pGVar23 = (GameLogicComponent *)GetGameLogic();
          Tile::GetPosInWorldCoordinates();
          FUN_010f1568(&local_148,pIVar27 + 0xb8);
                    /* try { // try from 00a5fffc to 00b60443 has its CatchHandler @ 00a6585c */
          GameLogicComponent::PlayPositioned(pGVar23,auStack_140,&local_148);
          puVar20 = (undefined8 *)(local_148 + -0x18);
          if (puVar20 != &DAT_016128d0) {
            piVar24 = (int *)(local_148 + -8);
            do {
              iVar12 = *piVar24;
              cVar4 = '\x01';
              bVar5 = (bool)ExclusiveMonitorPass(piVar24,0x10);
              if (bVar5) {
                *piVar24 = iVar12 + -1;
                cVar4 = ExclusiveMonitorsStatus();
              }
            } while (cVar4 != '\0');
LAB_00a6070c:
            if (iVar12 < 1) {
              operator_delete(puVar20);
            }
          }
        }
      }
      break;
    case 0x29:
switchD_00a5f478_caseD_29:
      sVar10 = Tile::GetItemID(param_1);
      if (sVar10 == 0x1746) {
        if (((byte)param_1[8] >> 6 & 1) != 0) {
LAB_00a5f928:
          uVar25 = GetTick(0);
          uVar28 = 0x1b4e81b5;
LAB_00a5f93c:
          uVar28 = (uint)((uVar25 & 0xffffffff) * (ulong)uVar28 >> 0x25);
LAB_00a5fe0c:
          uVar28 = uVar14 + (uVar28 & 1) + 1;
        }
      }
      else {
        iVar12 = World::GetActiveWeatherType(*(World **)(this + 8));
        if ((iVar12 == *(int *)(pIVar27 + 0xc4)) ||
           ((iVar12 = World::GetActiveWeatherType(*(World **)(this + 8)), iVar12 == 0 &&
            (*(int *)(pIVar27 + 0xc4) == 4)))) goto LAB_00a5f928;
      }
      break;
    case 0x2b:
      if (*(int *)(this + 0x128) < 7) {
        Tile::RemoveFlag(param_1,0x40);
        uVar28 = *(int *)(this + 0x128) + uVar14;
      }
      else {
        uVar15 = GetTick(0);
        uVar28 = 0;
        if (*(uint *)(pIVar27 + 0xc4) != 0) {
          uVar28 = uVar15 / *(uint *)(pIVar27 + 0xc4);
        }
        uVar28 = uVar14 + (uVar28 & 1) + 7;
        if (((byte)param_1[8] >> 6 & 1) == 0) {
          Tile::SetFlag(param_1,0x40);
          pGVar23 = (GameLogicComponent *)GetGameLogic();
          Tile::GetPosInWorldCoordinates();
          FUN_010f1568(&local_120,pIVar27 + 0xb8);
          GameLogicComponent::PlayPositioned(pGVar23,auStack_118,&local_120);
          puVar20 = (undefined8 *)(local_120 + -0x18);
          if (puVar20 != &DAT_016128d0) {
            piVar24 = (int *)(local_120 + -8);
            do {
              iVar12 = *piVar24;
              cVar4 = '\x01';
              bVar5 = (bool)ExclusiveMonitorPass(piVar24,0x10);
              if (bVar5) {
                *piVar24 = iVar12 + -1;
                cVar4 = ExclusiveMonitorsStatus();
              }
            } while (cVar4 != '\0');
            goto LAB_00a6070c;
          }
        }
      }
      break;
    case 0x2d:
      sVar10 = Tile::GetItemID(param_1);
      if (sVar10 == 0x1268) {
        if ((*(ushort *)(param_1 + 8) & 0x40) == 0) {
          uVar14 = uVar14 + 2;
        }
                    /* try { // try from 00a5faa0 to 00b5ffb7 has its CatchHandler @ 00a6585c */
        uVar25 = GetTick(0);
        uVar28 = ((uint)((uVar25 & 0xffffffff) / 400) & 1) + uVar14;
      }
      else if (((*(ushort *)(param_1 + 8) & 0x40) != 0) &&
              (sVar10 = Tile::GetItemID(param_1), sVar10 != 0xebc)) {
        uVar28 = uVar14 + 1;
      }
      break;
    case 0x2e:
      uVar28 = uVar14 + 2;
      if ((*(ushort *)(param_1 + 8) & 0x40) == 0) {
        uVar28 = uVar14;
      }
      uVar25 = GetTick(0);
      uVar28 = uVar28 + ((uint)((uVar25 & 0xffffffff) / 500) & 1);
    }
  }
  else {
    if (0x6b < iVar12) {
      if (iVar12 < 0x77) {
        if (iVar12 == 0x6c) goto switchD_00a5f478_caseD_7;
        if (iVar12 == 0x6e) goto switchD_00a5f478_caseD_21;
      }
      else {
        if (iVar12 == 0x77) goto switchD_00a5f478_caseD_21;
        if (iVar12 == 0x7a) {
          pGVar23 = (GameLogicComponent *)GetGameLogic();
          pNVar22 = (NetAvatar *)GameLogicComponent::GetLocalPlayer(pGVar23);
          uVar28 = PickVisualOnTheFly_BoomBox2
                             (this,param_1,pIVar27,pSVar18,uVar14,pNVar22,(float *)(this + 0x108),
                              (string *)(this + 0x100));
        }
      }
      goto switchD_00a5f478_caseD_4;
    }
    switch(iVar12) {
    case 0x3e:
      lVar16 = GetApp();
      if (*(int *)(lVar16 + 0x1128) < 0x1e) break;
      uVar28 = (*(ushort *)(param_1 + 8) >> 6 ^ 0xffffffff) & 1;
      goto LAB_00a60574;
    case 0x41:
      if ((*(TileExtra **)(param_1 + 0x28) != (TileExtra *)0x0) &&
         (uVar25 = TileExtra::GetGrowth(*(TileExtra **)(param_1 + 0x28)),
         0x2a2 < ((uint)(uVar25 >> 7) & 0x1ffffff))) {
        uVar28 = uVar14 + 1;
      }
      break;
    case 0x46:
      if (((byte)param_1[8] >> 6 & 1) != 0) {
        uVar25 = Tile::DidEffectJustEnd(param_1);
        uVar28 = uVar14 + 1;
        if ((uVar25 & 1) != 0) {
          Tile::RemoveFlag(param_1,0x40);
        }
      }
      break;
    case 0x4b:
      goto switchD_00a5f478_caseD_21;
    case 0x51:
    case 0x59:
      goto switchD_00a5f478_caseD_29;
    case 0x52:
      uVar15 = *(uint *)(param_1 + 0x3c);
      pBVar19 = (BaseApp *)GetBaseApp();
      BaseApp::GetActiveTimingSystem(pBVar19);
      uVar11 = GetTick();
      if (uVar11 < uVar15) {
        uVar28 = uVar14 + 1;
      }
      break;
    case 0x5a:
      TVar2 = param_1[8];
LAB_00a603bc:
      uVar28 = uVar14 + 0x10;
      if (((byte)TVar2 & 0x40) == 0) {
        uVar28 = uVar14;
      }
      break;
    case 0x5b:
      if ((*(TileExtra **)(param_1 + 0x28) != (TileExtra *)0x0) &&
         (((byte)param_1[8] >> 6 & 1) != 0)) {
        iVar12 = TileExtra::GetGrowth(*(TileExtra **)(param_1 + 0x28));
        if (iVar12 == 0) {
          uVar28 = uVar14 + 3;
        }
        else {
          uVar25 = GetTick(0);
          if (((uVar25 & 0xffffffff) / 500 & 1) == 0) goto LAB_00a60154;
          uVar28 = uVar14 + 1;
        }
      }
      break;
    case 0x5c:
      uVar25 = GetTick(0);
      uVar28 = ((uint)((uVar25 & 0xffffffff) / 200) & 3) + uVar14;
      break;
    case 0x5d:
      if (*(int *)pIVar27 == 0x1f54) {
        if (((byte)param_1[8] >> 6 & 1) != 0) {
          uVar25 = GetTick(0);
          uVar28 = 0x10624dd3;
          goto LAB_00a5f93c;
        }
      }
      else {
        uVar15 = *(uint *)(param_1 + 0x3c);
        pBVar19 = (BaseApp *)GetBaseApp();
        BaseApp::GetActiveTimingSystem(pBVar19);
        uVar11 = GetTick();
        if (uVar11 < uVar15) {
          iVar12 = *(int *)(param_1 + 0x3c);
          pBVar19 = (BaseApp *)GetBaseApp();
          BaseApp::GetActiveTimingSystem(pBVar19);
          iVar13 = GetTick();
          if (0x3b6 < iVar12 - iVar13) {
            uVar28 = uVar14 + 1;
            break;
          }
        }
        uVar15 = *(uint *)(param_1 + 0x3c);
        pBVar19 = (BaseApp *)GetBaseApp();
        BaseApp::GetActiveTimingSystem(pBVar19);
        uVar11 = GetTick();
        if (uVar11 < uVar15) {
          iVar12 = *(int *)(param_1 + 0x3c);
          pBVar19 = (BaseApp *)GetBaseApp();
          BaseApp::GetActiveTimingSystem(pBVar19);
          iVar13 = GetTick();
          if (400 < iVar12 - iVar13) goto LAB_00a60154;
        }
        uVar15 = *(uint *)(param_1 + 0x3c);
        pBVar19 = (BaseApp *)GetBaseApp();
        BaseApp::GetActiveTimingSystem(pBVar19);
        uVar11 = GetTick();
        if (uVar11 < uVar15) {
          iVar12 = *(int *)(param_1 + 0x3c);
          pBVar19 = (BaseApp *)GetBaseApp();
          BaseApp::GetActiveTimingSystem(pBVar19);
          iVar13 = GetTick();
          uVar28 = (0 < iVar12 - iVar13) + uVar14;
        }
      }
      break;
    case 0x5e:
      if (((byte)param_1[8] >> 6 & 1) == 0) goto switchD_00a5f478_caseD_15;
LAB_00a60154:
      uVar28 = uVar14 + 2;
      break;
    case 0x5f:
      if (((byte)param_1[8] >> 6 & 1) != 0) {
        uVar25 = GetTick(0);
        uVar28 = (uint)((uVar25 & 0xffffffff) / 200);
        goto LAB_00a5fe0c;
      }
      break;
    case 0x60:
      if (((byte)param_1[8] >> 6 & 1) == 0) {
        lVar16 = *(long *)(param_1 + 0x28);
        if (((lVar16 != 0) && (*(int *)(lVar16 + 0xc) != 0)) &&
           (uVar28 = uVar14 + 2, *(int *)(lVar16 + 0x34) != *(int *)(lVar16 + 0xc))) {
          uVar28 = uVar14;
        }
      }
      else {
        uVar28 = uVar14 + 1;
      }
      break;
    case 0x62:
      if ((*(long *)(param_1 + 0x28) != 0) && (0 < *(int *)(*(long *)(param_1 + 0x28) + 0x34))) {
        uVar28 = uVar14 + 1;
        pGVar23 = (GameLogicComponent *)GetGameLogic();
        lVar16 = GameLogicComponent::GetLocalPlayer(pGVar23);
        if (lVar16 != 0) {
          pGVar23 = (GameLogicComponent *)GetGameLogic();
          pNVar22 = (NetAvatar *)GameLogicComponent::GetLocalPlayer(pGVar23);
          Tile::GetPosInWorldCoordinates();
          fVar30 = (float)NetAvatar::GetDistanceFromWorldPos(pNVar22,auStack_158);
          if (fVar30 < *(float *)(this + 0x108)) {
            *(float *)(this + 0x108) = fVar30;
            FUN_010f16e8(this + 0x100,pIVar27 + 0xb8);
          }
        }
      }
    }
  }
switchD_00a5f478_caseD_4:
  if ((*(int *)(pIVar27 + 4) == 0x26) &&
     (fVar30 = (float)Tile::GetFruitBloomProgressPercent(param_1), 1.0 <= fVar30)) {
    uVar14 = *(uint *)(param_1 + 0x3c);
    pBVar19 = (BaseApp *)GetBaseApp();
    BaseApp::GetActiveTimingSystem(pBVar19);
    uVar15 = GetTick();
    if (uVar14 <= uVar15) {
      uVar28 = uVar28 + 2;
    }
    goto LAB_00a60598;
  }
  iVar12 = *(int *)(pIVar27 + 0x28);
  uVar14 = uVar28;
  if ((iVar12 == 4) || (iVar12 == 10)) {
    iVar12 = *(int *)(pIVar27 + 4);
    if ((iVar12 == 0xb) || (iVar12 == 0x27)) goto LAB_00a60598;
    uVar15 = *(uint *)(pIVar27 + 0x34);
    if (uVar15 < 10) {
      if ((1 << (ulong)(uVar15 & 0x1f) & 0x398U) != 0) {
        uVar15 = GetTick(0);
        uVar28 = 0;
        if (*(uint *)(pIVar27 + 0xc4) != 0) {
          uVar28 = uVar15 / *(uint *)(pIVar27 + 0xc4);
        }
        uVar28 = *(uint *)(pSVar18 + 0x5c) & -(uVar28 & 1);
        goto LAB_00a60574;
      }
      if (uVar15 == 5) {
        uVar15 = GetTick(0);
        uVar14 = 0;
        if (*(uint *)(pIVar27 + 0xc4) != 0) {
          uVar14 = uVar15 / *(uint *)(pIVar27 + 0xc4);
        }
        uVar28 = uVar28 + (*(uint *)(pSVar18 + 0x5c) & -(uVar14 & 1)) * 2;
        goto LAB_00a60598;
      }
    }
    if (((iVar12 == 0x71) && (*(long *)(param_1 + 0x28) != 0)) &&
       (uVar14 = uVar28 + 2, *(int *)(*(long *)(param_1 + 0x28) + 0x34) < 1)) {
      uVar14 = uVar28;
    }
    uVar15 = GetTick(0);
    uVar28 = 0;
    if (*(uint *)(pIVar27 + 0xc4) != 0) {
      uVar28 = uVar15 / *(uint *)(pIVar27 + 0xc4);
    }
    uVar28 = uVar28 & 1;
  }
  else {
    if (iVar12 != 0x2a) goto LAB_00a60598;
    uVar28 = *(ushort *)(param_1 + 8) >> 6 & 1;
  }
LAB_00a60574:
  uVar28 = uVar28 + uVar14;
LAB_00a60598:
  if (lVar8 != local_68) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
  return uVar28;
}
