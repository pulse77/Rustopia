/* LevelTouchComponent::HandleTouchAtWorldCoordinates(CL_Vec2<float>, bool) */
void __thiscall
LevelTouchComponent::HandleTouchAtWorldCoordinates
          (LevelTouchComponent *this,float *param_2,ulong param_3)
{
  undefined4 uVar1;
  uint uVar2;
  char cVar3;
  byte bVar4;
  bool bVar5;
  byte bVar6;
  short sVar7;
  uint uVar8;
  uint uVar9;
  uint uVar10;
  uint uVar11;
  int iVar12;
  int iVar13;
  GameLogicComponent *pGVar14;
  long lVar15;
  NetAvatar *pNVar16;
  ulong uVar17;
  WorldTileMap *pWVar18;
  Tile *this_00;
  long lVar19;
  Tile *pTVar20;
  ClientNPCList *pCVar21;
  long *plVar22;
  undefined8 *puVar23;
  NetObjectManager *pNVar24;
  int *piVar25;
  ulong uVar26;
  code *pcVar27;
  ItemInfo *pIVar28;
  ItemInfo *pIVar29;
  float fVar30;
  float fVar31;
  float local_188;
  float local_184;
  undefined1 auStack_180 [8];
  long local_178;
  undefined1 auStack_170 [8];
  long local_168;
  undefined1 auStack_160 [8];
  long local_158;
  undefined1 auStack_150 [8];
  long local_148;
  undefined1 auStack_140 [8];
  long local_138;
  undefined1 auStack_130 [8];
  long local_128;
  undefined1 auStack_120 [8];
  long local_118;
  undefined1 auStack_110 [8];
  long local_108;
  undefined1 auStack_100 [8];
  long local_f8;
  undefined1 auStack_f0 [8];
  long local_e8;
  undefined1 auStack_e0 [8];
  long local_d8;
  float local_d0;
  float local_cc;
  float local_c8;
  float fStack_c4;
  undefined8 local_c0;
  undefined8 uStack_b8;
  float local_b0;
  float fStack_ac;
  float fStack_a8;
  float fStack_a4;
  void *local_a0;
  long local_98;
  undefined8 uStack_90;
  float local_88;
  float local_84;
  undefined1 auStack_80 [8];
  long local_78 [3];
  pGVar14 = (GameLogicComponent *)GetGameLogic();
  lVar15 = GameLogicComponent::GetLocalPlayer(pGVar14);
                    /* try { // try from 00998a44 to 00a98a4f has its CatchHandler @ 00999064 */
  if (lVar15 == 0) {
    return;
  }
  pGVar14 = (GameLogicComponent *)GetGameLogic();
  lVar15 = GameLogicComponent::GetLocalPlayer(pGVar14);
                    /* try { // try from 00998a54 to 00a98a6b has its CatchHandler @ 00998f9c */
  if (-1 < *(int *)(lVar15 + 0x1b44)) {
    return;
  }
  GetGameLogic();
  uVar8 = GameLogicComponent::DialogIsOpened();
  if ((uVar8 & 1) != 0) {
    return;
  }
  pGVar14 = (GameLogicComponent *)GetGameLogic();
  pNVar16 = (NetAvatar *)GameLogicComponent::GetLocalPlayer(pGVar14);
  lVar15 = NetAvatar::GetClothingItems(pNVar16);
  if (*(short *)(lVar15 + 8) == 0x10a4) {
    return;
  }
                    /* try { // try from 00998a8c to 00a98a93 has its CatchHandler @ 00998ee8 */
  g_bIsTouchingTooFarAway = 0;
  if (this[0xb4] != (LevelTouchComponent)0x0) {
    g_bIsTouchingTooFarAway = 0;
    return;
  }
  pGVar14 = (GameLogicComponent *)GetGameLogic();
  lVar15 = GameLogicComponent::GetLocalPlayer(pGVar14);
  uVar17 = AvatarRenderData::CanPunchOrBuildNow((AvatarRenderData *)(lVar15 + 0x308));
  if ((uVar17 & 1) == 0) {
    return;
  }
  pGVar14 = (GameLogicComponent *)GetGameLogic();
  lVar15 = GameLogicComponent::GetLocalPlayer(pGVar14);
  if (*(int *)(lVar15 + 0x180) != 0) {
LAB_00998bdc:
    pGVar14 = (GameLogicComponent *)GetGameLogic();
    lVar15 = GameLogicComponent::GetLocalPlayer(pGVar14);
    if ((*(byte *)(lVar15 + 0x1b9) >> 3 & 1) != 0) {
      lVar15 = GetGameLogic();
      pGVar14 = (GameLogicComponent *)GetGameLogic();
      lVar19 = GameLogicComponent::GetLocalPlayer(pGVar14);
      uVar1 = *(undefined4 *)(lVar19 + 0x30);
      FUN_010edbf8(local_78,"`!(Can\'t, you are frozen!)``",auStack_80);
      TextManager::AddText((TextManager *)(lVar15 + 0x168),uVar1,local_78,0,1);
      if ((undefined8 *)(local_78[0] + -0x18) != &DAT_016128d0) {
        piVar25 = (int *)(local_78[0] + -8);
        do {
          iVar12 = *piVar25;
          cVar3 = '\x01';
          bVar5 = (bool)ExclusiveMonitorPass(piVar25,0x10);
          if (bVar5) {
            *piVar25 = iVar12 + -1;
            cVar3 = ExclusiveMonitorsStatus();
          }
        } while (cVar3 != '\0');
        if (iVar12 < 1) {
          operator_delete((undefined8 *)(local_78[0] + -0x18));
        }
      }
    }
    return;
  }
  pGVar14 = (GameLogicComponent *)GetGameLogic();
  lVar15 = GameLogicComponent::GetLocalPlayer(pGVar14);
  if ((*(byte *)(lVar15 + 0x1b9) >> 3 & 1) != 0) goto LAB_00998bdc;
  lVar15 = GetGameLogic();
  uVar8 = *(uint *)(lVar15 + 0x1d0);
  lVar15 = GetItemInfoManager();
  pIVar28 = (ItemInfo *)(*(long *)(lVar15 + 8) + (long)(int)uVar8 * 0x198);
  pIVar29 = pIVar28 + 4;
  uVar2 = *(uint *)pIVar29;
  pGVar14 = (GameLogicComponent *)GetGameLogic();
  pWVar18 = (WorldTileMap *)GameLogicComponent::GetTileMap(pGVar14);
  local_88 = *param_2;
  local_84 = param_2[1];
  this_00 = (Tile *)WorldTileMap::GetTileAtWorldPos(pWVar18,&local_88);
                    /* try { // try from 00998b0c to 00a98b0f has its CatchHandler @ 00998ee4 */
  uVar11 = *(uint *)pIVar29;
                    /* try { // try from 00998b10 to 00a99313 has its CatchHandler @ 00998824 */
  if (((uVar11 == 0x25) || (uVar11 == 0x81)) || (uVar11 == 0x40)) {
    if (this_00 == (Tile *)0x0) {
      return;
    }
    sVar7 = Tile::GetItemID(this_00);
    if ((((sVar7 != 0x76e) && (sVar7 = Tile::GetItemID(this_00), sVar7 != 0xb82)) &&
        ((sVar7 = Tile::GetItemID(this_00), sVar7 != 0x101c &&
         ((sVar7 = Tile::GetItemID(this_00), sVar7 != 0x1652 &&
          (sVar7 = Tile::GetItemID(this_00), sVar7 != 0x10a8)))))) &&
       ((lVar15 = GetItemInfoManager(),
        *(int *)(*(long *)(lVar15 + 8) + (ulong)*(ushort *)(this_00 + 4) * 0x198 + 4) != 0x62 &&
        (sVar7 = Tile::GetItemID(this_00), sVar7 != 0x11e6)))) {
      return;
    }
  }
  else if (this_00 == (Tile *)0x0) {
    return;
  }
  if (uVar2 == 0) {
    *(uint *)(this + 0x98) = (uint)*(ushort *)(this_00 + 0xc);
    if ((param_3 & 1) != 0) {
      pGVar14 = (GameLogicComponent *)GetGameLogic();
      GameLogicComponent::GetLocalPlayer(pGVar14);
      pTVar20 = (Tile *)NetAvatar::GetTileWeAreOver();
      if (((pTVar20 == this_00) && (uVar17 = Tile::IsDoor(this_00), (uVar17 & 1) != 0)) &&
         (lVar15 = GetItemInfoManager(),
         *(int *)(*(long *)(lVar15 + 8) + (ulong)*(ushort *)(this_00 + 4) * 0x198 + 4) != 0x2b)) {
        pGVar14 = (GameLogicComponent *)GetGameLogic();
        pNVar16 = (NetAvatar *)GameLogicComponent::GetLocalPlayer(pGVar14);
        NetAvatar::OnUseDoor(pNVar16,this_00,false);
        return;
      }
      sVar7 = Tile::GetItemID(this_00);
      if ((sVar7 == 0x1268) && (((byte)this_00[8] >> 6 & 1) != 0)) {
        pGVar14 = (GameLogicComponent *)GetGameLogic();
        lVar15 = GameLogicComponent::GetLocalPlayer(pGVar14);
        uVar17 = PlayerAdventure::HasItemID((PlayerAdventure *)(lVar15 + 0x298),0x6a4);
        if ((uVar17 & 1) != 0) {
          pGVar14 = (GameLogicComponent *)GetGameLogic();
          GameLogicComponent::RequestTileActivate(pGVar14,this_00);
        }
      }
    }
  }
  else {
    if (*(uint *)(this + 0x98) == (uint)*(ushort *)(this_00 + 0xc)) {
      return;
    }
    *(uint *)(this + 0x98) = (uint)*(ushort *)(this_00 + 0xc);
  }
  if (uVar8 == 0) {
    uVar8 = Tile::IsEditable(this_00);
    if ((uVar8 & 1) == 0) {
      lVar15 = GetGameLogic();
      lVar15 = PlayerItems::GetItemByID((PlayerItems *)(lVar15 + 400),0x12);
      uVar8 = 0;
      if (lVar15 != 0) {
        uVar8 = 0x12;
      }
    }
    else {
      uVar8 = 0x20;
    }
  }
  if (uVar2 == 0) {
    pGVar14 = (GameLogicComponent *)GetGameLogic();
    lVar15 = GameLogicComponent::GetLocalPlayer(pGVar14);
    if (*(int *)(lVar15 + 0x1d4) == 0x12) {
      pGVar14 = (GameLogicComponent *)GetGameLogic();
      pNVar16 = (NetAvatar *)GameLogicComponent::GetLocalPlayer(pGVar14);
      NetAvatar::OnPunchStart(pNVar16,this_00);
      *(uint *)(this + 0x98) = (uint)*(ushort *)(this_00 + 0xc);
      this[0xa8] = (LevelTouchComponent)0x0;
      return;
    }
  }
  local_98 = 0;
  uStack_90 = 0;
  local_a0 = (void *)0x0;
  pGVar14 = (GameLogicComponent *)GetGameLogic();
  GameLogicComponent::GetLocalPlayer(pGVar14);
  NetMoving::GetCollisionRectWorld();
  if (uVar8 == 0x12) {
    pGVar14 = (GameLogicComponent *)GetGameLogic();
    fVar30 = (float)GameLogicComponent::GetPunchRange(pGVar14);
LAB_00998e94:
    local_b0 = local_b0 - fVar30;
  }
  else {
    if (4 < uVar8 - 0x12ec) {
      pGVar14 = (GameLogicComponent *)GetGameLogic();
      fVar30 = (float)GameLogicComponent::GetBuildRange(pGVar14);
      goto LAB_00998e94;
    }
    pGVar14 = (GameLogicComponent *)GetGameLogic();
    pNVar16 = (NetAvatar *)GameLogicComponent::GetLocalPlayer(pGVar14);
    lVar15 = NetAvatar::GetClothingItems(pNVar16);
    if (*(short *)(lVar15 + 10) == 0x12e8) {
      pGVar14 = (GameLogicComponent *)GetGameLogic();
      fVar30 = (float)GameLogicComponent::GetBuildRange(pGVar14);
      fVar31 = 96.0;
    }
    else {
      pGVar14 = (GameLogicComponent *)GetGameLogic();
      fVar30 = (float)GameLogicComponent::GetBuildRange(pGVar14);
      fVar31 = 32.0;
    }
    fVar30 = fVar30 + fVar31;
    local_b0 = local_b0 - fVar30;
  }
  fStack_a8 = fVar30 + fStack_a8;
  fStack_ac = fStack_ac - fVar30;
  fStack_a4 = fVar30 + fStack_a4;
  pWVar18 = (WorldTileMap *)GetTileMap();
  uStack_b8 = CONCAT44(fStack_a4,fStack_a8);
  local_c0 = CONCAT44(fStack_ac,local_b0);
  WorldTileMap::AddTilesInWorldRect(pWVar18,&local_c0,&local_a0);
  if (local_98 - (long)local_a0 == 0) {
    bVar4 = 0;
  }
  else {
    bVar4 = 0;
    uVar17 = 0;
    uVar26 = 1;
    do {
      bVar4 = bVar4 | *(Tile **)((long)local_a0 + uVar17 * 8) == this_00;
      bVar5 = uVar26 < (ulong)(local_98 - (long)local_a0 >> 3);
      uVar17 = uVar26;
      uVar26 = (ulong)((int)uVar26 + 1);
    } while (bVar5);
  }
  pGVar14 = (GameLogicComponent *)GetGameLogic();
  lVar15 = GameLogicComponent::GetLocalPlayer(pGVar14);
  if (((uVar8 != 0xe78) && (uVar8 != 0x10bc)) &&
     ((uVar8 != 0x18b6 && (!(bool)(bVar4 | *(char *)(lVar15 + 0x1aa) != '\0'))))) {
    pGVar14 = (GameLogicComponent *)GetGameLogic();
    lVar15 = GameLogicComponent::GetLocalPlayer(pGVar14);
    local_c8 = *(float *)(lVar15 + 8) - *param_2;
    fStack_c4 = *(float *)(lVar15 + 0xc) - param_2[1];
    fVar30 = (float)CL_Vec2<float>::length((CL_Vec2<float> *)&local_c8);
    if (fVar30 < 150.0) {
      g_bIsTouchingTooFarAway = 1;
    }
    goto LAB_00999a90;
  }
  pGVar14 = (GameLogicComponent *)GetGameLogic();
  uVar9 = GameLogicComponent::IsBackgroundOrSuckerBuildingBackground(pGVar14,pIVar28);
  uVar11 = *(uint *)pIVar29;
  if (uVar2 == 0) {
    pGVar14 = (GameLogicComponent *)GetGameLogic();
    pNVar16 = (NetAvatar *)GameLogicComponent::GetLocalPlayer(pGVar14);
    NetAvatar::OnPunchStart(pNVar16,this_00);
  }
  if ((*(int *)pIVar28 == 0xc54) && (*(short *)(this_00 + 6) == 0)) goto LAB_00999a90;
  if (uVar2 == 0) {
    pCVar21 = (ClientNPCList *)GetClientNPCList();
    local_d0 = *param_2;
    local_cc = param_2[1];
    uVar10 = ClientNPCList::HandlePlayerPunch(pCVar21,&local_d0);
    if ((uVar10 & 1) != 0) goto LAB_00999a90;
  }
  uVar17 = IsFishPort(uVar8);
  if (((uVar17 & 1) == 0) || (*(short *)(this_00 + 6) == 0xbbc)) {
    bVar4 = 1;
  }
  else {
    plVar22 = (long *)GetAudioManager();
    pcVar27 = *(code **)(*plVar22 + 0x20);
    FUN_010edbf8(&local_d8,"audio/cant_place_tile.wav",auStack_e0);
    (*pcVar27)(plVar22,&local_d8,0,0,1,0);
    if ((undefined8 *)(local_d8 + -0x18) != &DAT_016128d0) {
      piVar25 = (int *)(local_d8 + -8);
      do {
                    /* try { // try from 009996f0 to 00a996f7 has its CatchHandler @ 009998a8 */
        iVar12 = *piVar25;
                    /* try { // try from 009996f8 to 00a99a57 has its CatchHandler @ 00999314 */
        cVar3 = '\x01';
        bVar5 = (bool)ExclusiveMonitorPass(piVar25,0x10);
        if (bVar5) {
          *piVar25 = iVar12 + -1;
          cVar3 = ExclusiveMonitorsStatus();
        }
      } while (cVar3 != '\0');
      if (iVar12 < 1) {
        operator_delete((undefined8 *)(local_d8 + -0x18));
      }
    }
    bVar4 = 0;
  }
  sVar7 = Tile::GetItemID(this_00);
  if ((uVar8 == 0x336) || (sVar7 == 0)) {
    if (uVar2 != 0) {
      if (uVar11 == 1) {
        plVar22 = (long *)GetAudioManager();
        pcVar27 = *(code **)(*plVar22 + 0x20);
        FUN_010edbf8(&local_e8,"audio/cant_place_tile.wav",auStack_f0);
        (*pcVar27)(plVar22,&local_e8,0,0,1,0);
        puVar23 = (undefined8 *)(local_e8 + -0x18);
        if (puVar23 != &DAT_016128d0) {
          piVar25 = (int *)(local_e8 + -8);
          do {
            iVar12 = *piVar25;
            cVar3 = '\x01';
            bVar5 = (bool)ExclusiveMonitorPass(piVar25,0x10);
            if (bVar5) {
              *piVar25 = iVar12 + -1;
              cVar3 = ExclusiveMonitorsStatus();
            }
          } while (cVar3 != '\0');
          goto LAB_009998dc;
        }
      }
      else if (((uVar9 & 1) == 0) || (*(ushort *)(this_00 + 6) != uVar8)) {
        pGVar14 = (GameLogicComponent *)GetGameLogic();
        uVar17 = GameLogicComponent::IsSeedOrSuckerPlantingSeed(pGVar14,pIVar28);
        if ((uVar17 & 1) == 0) {
          uVar11 = *(uint *)pIVar29;
                    /* try { // try from 00999398 to 00a993ab has its CatchHandler @ 00999a2c */
          if ((((uVar11 < 0x26) && ((1L << ((ulong)uVar11 & 0x3f) & 0x2000100108U) != 0)) ||
              (uVar11 == 0x81)) || (uVar11 == 0x6b)) {
            this[0xa8] = (LevelTouchComponent)0x0;
          }
          uVar11 = *(uint *)(this + 0xc0);
          uVar9 = GetTick(1);
          if (uVar11 <= uVar9) {
            iVar12 = GetTick(1);
            *(int *)(this + 0xc0) = iVar12 + 0x50;
            uVar11 = *(uint *)pIVar29;
                    /* try { // try from 009993d0 to 00a993d7 has its CatchHandler @ 009997b8 */
            if (((uVar11 < 0x26) && ((1L << ((ulong)uVar11 & 0x3f) & 0x2000100100U) != 0)) ||
               ((uVar11 == 0x81 || (uVar11 == 0x6b)))) {
              uVar11 = *(uint *)(this + 0xc4);
              uVar9 = GetTick(1);
              if (uVar9 < uVar11) goto LAB_009998ec;
              iVar12 = GetTick(1);
                    /* try { // try from 0099941c to 00a9942f has its CatchHandler @ 00999a30 */
              *(int *)(this + 0xc4) = iVar12 + 0x14d;
              uVar11 = *(uint *)pIVar29;
            }
            if (uVar11 == 8) {
              GetGameLogic();
              uVar17 = World::ConsumablesAreJammed();
              if ((uVar17 & 1) != 0) {
                pGVar14 = (GameLogicComponent *)GetGameLogic();
                lVar15 = GameLogicComponent::GetLocalPlayer(pGVar14);
                    /* try { // try from 00999454 to 00a9945b has its CatchHandler @ 009997cc */
                    /* try { // try from 0099945c to 00a9958f has its CatchHandler @ 00999314 */
                if ((((*(char *)(lVar15 + 0x1a9) == '\0') && (*(char *)(lVar15 + 0x1aa) == '\0')) ||
                    ((*(byte *)(lVar15 + 0x1b8) & 1) == 0)) &&
                   (((iVar12 = *(int *)pIVar28, 4 < iVar12 - 0x12ecU && (iVar12 != 0x4c4)) &&
                    (iVar12 != 0x12ea)))) {
                  plVar22 = (long *)GetAudioManager();
                  pcVar27 = *(code **)(*plVar22 + 0x20);
                  FUN_010edbf8(&local_108,"audio/cant_place_tile.wav",auStack_110);
                  (*pcVar27)(plVar22,&local_108,0,0,1,0);
                  if ((undefined8 *)(local_108 + -0x18) != &DAT_016128d0) {
                    piVar25 = (int *)(local_108 + -8);
                    do {
                      iVar12 = *piVar25;
                      cVar3 = '\x01';
                      bVar5 = (bool)ExclusiveMonitorPass(piVar25,0x10);
                      if (bVar5) {
                        *piVar25 = iVar12 + -1;
                        cVar3 = ExclusiveMonitorsStatus();
                      }
                    } while (cVar3 != '\0');
                    if (iVar12 < 1) {
                      operator_delete((undefined8 *)(local_108 + -0x18));
                    }
                  }
                  lVar15 = GetGameLogic();
                  FUN_010edbf8(&local_118,"(Not allowed to use consumables here!)",auStack_120);
                  TextManager::AddTextByTile
                            ((TextManager *)(lVar15 + 0x168),this_00,&local_118,0,1,2,0);
                  if ((undefined8 *)(local_118 + -0x18) != &DAT_016128d0) {
                    piVar25 = (int *)(local_118 + -8);
                    do {
                      iVar12 = *piVar25;
                      cVar3 = '\x01';
                      bVar5 = (bool)ExclusiveMonitorPass(piVar25,0x10);
                      if (bVar5) {
                        *piVar25 = iVar12 + -1;
                        cVar3 = ExclusiveMonitorsStatus();
                      }
                    } while (cVar3 != '\0');
                    if (iVar12 < 1) {
                      operator_delete((undefined8 *)(local_118 + -0x18));
                    }
                  }
                  bVar4 = 0;
                }
              }
            }
            pGVar14 = (GameLogicComponent *)GetGameLogic();
            pNVar16 = (NetAvatar *)GameLogicComponent::GetLocalPlayer(pGVar14);
            NetAvatar::OnTileCreate(pNVar16,this_00,uVar8);
            goto LAB_009998f0;
          }
        }
        else {
          pWVar18 = (WorldTileMap *)GetTileMap();
          uVar17 = WorldTileMap::CanTreeGrowHere(pWVar18,this_00);
          if ((uVar17 & 1) == 0) {
            if ((param_3 & 1) != 0) {
              lVar15 = GetGameLogic();
              FUN_010edbf8(&local_f8,"(Can\'t plant a tree in the air!)",auStack_100);
              TextManager::AddTextByTile((TextManager *)(lVar15 + 0x168),this_00,&local_f8,0,1,2,0);
              if ((undefined8 *)(local_f8 + -0x18) != &DAT_016128d0) {
                piVar25 = (int *)(local_f8 + -8);
                do {
                  iVar12 = *piVar25;
                  cVar3 = '\x01';
                  bVar5 = (bool)ExclusiveMonitorPass(piVar25,0x10);
                  if (bVar5) {
                    *piVar25 = iVar12 + -1;
                    cVar3 = ExclusiveMonitorsStatus();
                  }
                } while (cVar3 != '\0');
                if (iVar12 < 1) {
                  operator_delete((undefined8 *)(local_f8 + -0x18));
                }
              }
            }
            goto LAB_00999a90;
          }
          uVar11 = *(uint *)(this + 0xc0);
          uVar9 = GetTick(1);
          if (uVar11 <= uVar9) {
            iVar12 = GetTick(1);
            *(int *)(this + 0xc0) = iVar12 + 0x50;
            pGVar14 = (GameLogicComponent *)GetGameLogic();
            pNVar16 = (NetAvatar *)GameLogicComponent::GetLocalPlayer(pGVar14);
            NetAvatar::OnTileCreate(pNVar16,this_00,uVar8);
            goto LAB_009998f0;
          }
        }
      }
      goto LAB_009998ec;
    }
LAB_009998f0:
    uVar10 = *(uint *)pIVar29;
  }
  else {
    if (uVar2 == 0) goto LAB_009998f0;
    if (uVar11 == 1) {
      uVar11 = Tile::IsEditable(this_00);
      if ((uVar11 & 1) == 0) {
        plVar22 = (long *)GetAudioManager();
        pcVar27 = *(code **)(*plVar22 + 0x20);
        FUN_010edbf8(&local_128,"audio/cant_place_tile.wav",auStack_130);
        (*pcVar27)(plVar22,&local_128,0,0,1,0);
        puVar23 = (undefined8 *)(local_128 + -0x18);
        if (puVar23 != &DAT_016128d0) {
          piVar25 = (int *)(local_128 + -8);
          do {
            iVar12 = *piVar25;
            cVar3 = '\x01';
            bVar5 = (bool)ExclusiveMonitorPass(piVar25,0x10);
            if (bVar5) {
              *piVar25 = iVar12 + -1;
              cVar3 = ExclusiveMonitorsStatus();
            }
          } while (cVar3 != '\0');
LAB_009998dc:
          if (iVar12 < 1) {
            operator_delete(puVar23);
          }
        }
        goto LAB_009998ec;
      }
      goto LAB_009998f0;
    }
    if ((uVar9 & 1) != 0) {
      if ((*(ushort *)(this_00 + 6) == uVar8) ||
         (uVar11 = *(uint *)(this + 0xc0), uVar9 = GetTick(1), uVar9 < uVar11)) goto LAB_009998ec;
      iVar12 = GetTick(1);
      *(int *)(this + 0xc0) = iVar12 + 0x50;
      pGVar14 = (GameLogicComponent *)GetGameLogic();
      pNVar16 = (NetAvatar *)GameLogicComponent::GetLocalPlayer(pGVar14);
      NetAvatar::OnTileCreate(pNVar16,this_00,uVar8);
      goto LAB_009998f0;
    }
    uVar17 = Tile::IsEditable(this_00);
    if ((uVar17 & 1) == 0) {
      pGVar14 = (GameLogicComponent *)GetGameLogic();
      uVar11 = GameLogicComponent::IsSeedOrSuckerPlantingSeed(pGVar14,pIVar28);
                    /* try { // try from 00999590 to 00a995a3 has its CatchHandler @ 00999a48 */
      if ((((uVar11 & 1) == 0) && (uVar11 = *(uint *)pIVar29, uVar11 != 8)) &&
         ((uVar11 != 0x14 && (uVar11 != 0x6b)))) {
        plVar22 = (long *)GetAudioManager();
        pcVar27 = *(code **)(*plVar22 + 0x20);
        FUN_010edbf8(&local_158,"audio/cant_place_tile.wav",auStack_160);
        (*pcVar27)(plVar22,&local_158,0,0,1,0);
        puVar23 = (undefined8 *)(local_158 + -0x18);
        if (puVar23 != &DAT_016128d0) {
          piVar25 = (int *)(local_158 + -8);
          do {
            iVar12 = *piVar25;
            cVar3 = '\x01';
            bVar5 = (bool)ExclusiveMonitorPass(piVar25,0x10);
            if (bVar5) {
              *piVar25 = iVar12 + -1;
              cVar3 = ExclusiveMonitorsStatus();
            }
          } while (cVar3 != '\0');
          goto LAB_009998dc;
        }
LAB_009998ec:
        bVar4 = 0;
      }
      else {
        pGVar14 = (GameLogicComponent *)GetGameLogic();
        uVar17 = GameLogicComponent::IsSeedOrSuckerPlantingSeed(pGVar14,pIVar28);
                    /* try { // try from 009995cc to 00a995d3 has its CatchHandler @ 00999868 */
        if (((uVar17 & 1) == 0) ||
           ((uVar11 = Tile::IsTree(this_00), (uVar11 & 1) == 0 &&
            (sVar7 = Tile::GetItemID(this_00), sVar7 != 0x262)))) {
          uVar11 = *(uint *)pIVar29;
                    /* try { // try from 009996b4 to 00a996c7 has its CatchHandler @ 00999a4c */
          if (((uVar11 < 0x26) && ((1L << ((ulong)uVar11 & 0x3f) & 0x2000100100U) != 0)) ||
             ((uVar11 == 0x81 || (uVar11 == 0x6b)))) {
            uVar11 = *(uint *)(this + 0xc4);
            uVar9 = GetTick(1);
            if (uVar11 <= uVar9) {
              iVar12 = GetTick(1);
              *(int *)(this + 0xc4) = iVar12 + 0x14d;
            }
            uVar10 = *(uint *)pIVar29;
            bVar4 = bVar4 & uVar11 <= uVar9;
            if (uVar10 != 8) goto LAB_009998f8;
            GetGameLogic();
            uVar17 = World::ConsumablesAreJammed();
            if ((uVar17 & 1) != 0) {
              pGVar14 = (GameLogicComponent *)GetGameLogic();
              lVar15 = GameLogicComponent::GetLocalPlayer(pGVar14);
              if (((*(char *)(lVar15 + 0x1a9) == '\0') && (*(char *)(lVar15 + 0x1aa) == '\0')) ||
                 ((*(byte *)(lVar15 + 0x1b8) & 1) == 0)) {
                plVar22 = (long *)GetAudioManager();
                pcVar27 = *(code **)(*plVar22 + 0x20);
                FUN_010edbf8(&local_168,"audio/cant_place_tile.wav",auStack_170);
                (*pcVar27)(plVar22,&local_168,0,0,1,0);
                if ((undefined8 *)(local_168 + -0x18) != &DAT_016128d0) {
                  piVar25 = (int *)(local_168 + -8);
                  do {
                    iVar12 = *piVar25;
                    /* try { // try from 00999c04 to 00a99c13 has its CatchHandler @ 00999ddc */
                    cVar3 = '\x01';
                    bVar5 = (bool)ExclusiveMonitorPass(piVar25,0x10);
                    if (bVar5) {
                      *piVar25 = iVar12 + -1;
                      cVar3 = ExclusiveMonitorsStatus();
                    }
                  } while (cVar3 != '\0');
                  if (iVar12 < 1) {
                    operator_delete((undefined8 *)(local_168 + -0x18));
                  }
                }
                lVar15 = GetGameLogic();
                FUN_010edbf8(&local_178,"(Not allowed to use consumables here!)",auStack_180);
                TextManager::AddTextByTile
                          ((TextManager *)(lVar15 + 0x168),this_00,&local_178,0,1,2,0);
                puVar23 = (undefined8 *)(local_178 + -0x18);
                if (puVar23 != &DAT_016128d0) {
                  piVar25 = (int *)(local_178 + -8);
                  do {
                    iVar12 = *piVar25;
                    cVar3 = '\x01';
                    bVar5 = (bool)ExclusiveMonitorPass(piVar25,0x10);
                    if (bVar5) {
                      *piVar25 = iVar12 + -1;
                      cVar3 = ExclusiveMonitorsStatus();
                    }
                  } while (cVar3 != '\0');
                  goto LAB_009998dc;
                }
                goto LAB_009998ec;
              }
            }
          }
        }
        else {
          uVar11 = *(uint *)(this + 0xc0);
                    /* try { // try from 009995d4 to 00a996b3 has its CatchHandler @ 00999314 */
          uVar9 = GetTick(1);
          if (uVar9 < uVar11) goto LAB_009998ec;
          iVar12 = GetTick(1);
          *(int *)(this + 0xc0) = iVar12 + 0x50;
          pGVar14 = (GameLogicComponent *)GetGameLogic();
          pNVar16 = (NetAvatar *)GameLogicComponent::GetLocalPlayer(pGVar14);
          NetAvatar::OnTileCreate(pNVar16,this_00,uVar8);
        }
      }
      goto LAB_009998f0;
    }
    if ((param_3 & 1) == 0) goto LAB_00999a90;
    uVar11 = *(uint *)pIVar29;
                    /* try { // try from 00999314 to 00a99397 has its CatchHandler @ 00999314
    if (((0x25 < uVar11) || ((1L << ((ulong)uVar11 & 0x3f) & 0x2000100100U) == 0)) &&
       ((uVar11 != 0x81 && (uVar11 != 0x6b)))) goto LAB_009998f0;
    uVar11 = *(uint *)(this + 0xc4);
    uVar9 = GetTick(1);
    if (uVar9 < uVar11) {
LAB_00999354:
      bVar4 = 0;
      this[0xa8] = (LevelTouchComponent)0x0;
    }
    else {
      iVar12 = GetTick(1);
      uVar11 = *(uint *)(this + 0xc0);
      *(int *)(this + 0xc4) = iVar12 + 0x14d;
      uVar9 = GetTick(1);
      if (uVar9 < uVar11) goto LAB_00999354;
      iVar12 = GetTick(1);
      *(int *)(this + 0xc0) = iVar12 + 0x50;
    }
    uVar10 = *(uint *)pIVar29;
    if (uVar10 == 8) {
      GetGameLogic();
      uVar17 = World::ConsumablesAreJammed();
      if ((uVar17 & 1) != 0) {
        pGVar14 = (GameLogicComponent *)GetGameLogic();
        lVar15 = GameLogicComponent::GetLocalPlayer(pGVar14);
        if (((*(char *)(lVar15 + 0x1a9) == '\0') && (*(char *)(lVar15 + 0x1aa) == '\0')) ||
           ((*(byte *)(lVar15 + 0x1b8) & 1) == 0)) {
          plVar22 = (long *)GetAudioManager();
          pcVar27 = *(code **)(*plVar22 + 0x20);
          FUN_010edbf8(&local_138,"audio/cant_place_tile.wav",auStack_140);
          (*pcVar27)(plVar22,&local_138,0,0,1,0);
          if ((undefined8 *)(local_138 + -0x18) != &DAT_016128d0) {
            piVar25 = (int *)(local_138 + -8);
            do {
              iVar12 = *piVar25;
              cVar3 = '\x01';
              bVar5 = (bool)ExclusiveMonitorPass(piVar25,0x10);
              if (bVar5) {
                *piVar25 = iVar12 + -1;
                cVar3 = ExclusiveMonitorsStatus();
              }
            } while (cVar3 != '\0');
            if (iVar12 < 1) {
              operator_delete((undefined8 *)(local_138 + -0x18));
            }
          }
          lVar15 = GetGameLogic();
          FUN_010edbf8(&local_148,"(Not allowed to use consumables here!)",auStack_150);
          TextManager::AddTextByTile((TextManager *)(lVar15 + 0x168),this_00,&local_148,0,1,2,0);
          if ((undefined8 *)(local_148 + -0x18) != &DAT_016128d0) {
            piVar25 = (int *)(local_148 + -8);
            do {
              iVar12 = *piVar25;
              cVar3 = '\x01';
              bVar5 = (bool)ExclusiveMonitorPass(piVar25,0x10);
              if (bVar5) {
                *piVar25 = iVar12 + -1;
                cVar3 = ExclusiveMonitorsStatus();
              }
            } while (cVar3 != '\0');
            if (iVar12 < 1) {
              operator_delete((undefined8 *)(local_148 + -0x18));
            }
          }
          bVar4 = 0;
          this[0xa8] = (LevelTouchComponent)0x0;
        }
      }
      goto LAB_009998f0;
    }
  }
LAB_009998f8:
  if ((uVar10 == 0x38) && (uVar17 = Tile::IsCrystal(this_00), (uVar17 & 1) != 0)) {
    uVar11 = *(uint *)(this + 0xc0);
    uVar9 = GetTick(1);
    if (uVar9 < uVar11) {
      bVar4 = 0;
    }
    else {
      iVar12 = GetTick(1);
      *(int *)(this + 0xc0) = iVar12 + 0x50;
      pGVar14 = (GameLogicComponent *)GetGameLogic();
      pNVar16 = (NetAvatar *)GameLogicComponent::GetLocalPlayer(pGVar14);
      NetAvatar::OnTileCreate(pNVar16,this_00,uVar8);
    }
  }
  lVar15 = GetGameLogic();
  iVar12 = PlayerItems::GetClothingIDByBodyPart((PlayerItems *)(lVar15 + 400),5);
  lVar15 = GetGameLogic();
  iVar13 = PlayerItems::GetClothingIDByBodyPart((PlayerItems *)(lVar15 + 400),6);
  if ((iVar12 == 0xcca) || (bVar6 = 0, iVar12 == 0x6d4)) {
    bVar6 = IsFuelPack(iVar13);
    bVar6 = uVar8 == 0x12 & (bVar6 ^ 1);
  }
  if ((uVar8 == 0x12 && ((iVar12 == 0xe84 || iVar12 == 0x17c6) && iVar13 != 0xe82) || bVar6 != 0) ||
     ((bool)(bVar4 ^ 1))) goto LAB_00999a90;
  uVar11 = *(uint *)pIVar29;
  if (((uVar11 < 0x26) && ((1L << ((ulong)uVar11 & 0x3f) & 0x2000100100U) != 0)) ||
     ((uVar11 == 0x81 || (uVar11 == 0x6b)))) {
    this[0xa8] = (LevelTouchComponent)0x0;
  }
  if (uVar2 == 0) {
    if ((*(short *)(this_00 + 6) == 0) && (*(short *)(this_00 + 4) == 0)) {
      lVar15 = GetGameLogic();
      iVar12 = PlayerItems::GetClothingIDByBodyPart((PlayerItems *)(lVar15 + 400),5);
      if (iVar12 != 0xe84) {
        pNVar24 = (NetObjectManager *)GetNetObjMgr();
        local_188 = *param_2;
        local_184 = param_2[1];
        lVar15 = NetObjectManager::GetObjectByWorldPos(pNVar24,&local_188);
        if (lVar15 == 0) goto LAB_00999a90;
        goto LAB_00999a80;
      }
    }
    pGVar14 = (GameLogicComponent *)GetGameLogic();
    lVar15 = GameLogicComponent::GetLocalPlayer(pGVar14);
    if (*(float *)(lVar15 + 0x1b80) + *(float *)(lVar15 + 0x1b8c) * -0.5 != 0.0) goto LAB_00999a90;
    pGVar14 = (GameLogicComponent *)GetGameLogic();
    GameLogicComponent::OnPacketRequiringReplySent(pGVar14);
  }
LAB_00999a80:
  pGVar14 = (GameLogicComponent *)GetGameLogic();
  GameLogicComponent::RequestTileChange(pGVar14,this_00,uVar8);
LAB_00999a90:
  if (local_a0 == (void *)0x0) {
    return;
  }
  operator_delete(local_a0);
  return;
}