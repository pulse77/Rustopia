
/* WARNING: Removing unreachable block (ram,0x00bffdf4) */
/* WARNING: Removing unreachable block (ram,0x00bffe14) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Mascot::RenderItem(ItemInfo*, BkgdPineapple*, CL_Vec2<float>, float, float) */

void Background_Mascot::RenderItem
               (float param_1_00,float param_2_00,ItemInfo *param_1,float *param_2,float *param_5)

{
  char cVar1;
  char cVar2;
  bool bVar3;
  long lVar4;
  int iVar5;
  uint uVar6;
  undefined4 uVar7;
  uint uVar8;
  long lVar9;
  TileSheetManager *pTVar10;
  undefined8 uVar11;
  GameLogicComponent *pGVar12;
  long lVar13;
  ResourceManager *this;
  SurfaceAnim *this_00;
  ItemInfo IVar14;
  undefined1 *puVar15;
  uint uVar16;
  undefined8 *puVar17;
  int iVar18;
  int *piVar19;
  float fVar20;
  float fVar21;
  SurfaceAnim *pSVar22;
  PetRenderer *pPVar23;
  undefined8 local_150;
  undefined1 local_148 [8];
  undefined8 local_140;
  undefined1 local_138 [8];
  undefined8 local_130;
  undefined1 local_128 [8];
  undefined8 local_120;
  undefined1 local_118 [8];
  undefined8 local_110;
  undefined1 local_108 [8];
  undefined8 local_100;
  undefined1 local_f8 [8];
  int local_f0;
  int local_ec;
  int aiStack_e8 [2];
  float local_e0;
  float fStack_dc;
  undefined8 local_d8;
  undefined1 local_d0 [8];
  undefined8 local_c8;
  undefined1 local_c0 [8];
  undefined1 auStack_b8 [8];
  long local_b0;
  long local_a8;
  int local_a0;
  int local_9c;
  long local_98;
  
  lVar4 = ___stack_chk_guard;
  local_98 = ___stack_chk_guard;
  lVar9 = GetWorldRenderer();
  if (lVar9 == 0) goto LAB_00bffd74;
  GetFramesFromItemInfo(param_1,&local_9c,&local_a0);
  iVar18 = (int)*(ulong *)param_1;
  if (iVar18 == 0) goto LAB_00bffd74;
  cVar1 = *(char *)(param_2 + 7);
  fVar21 = param_2[4];
  pPVar23._0_4_ = (PetRenderer *)(param_2[6] * param_2_00);
  pSVar22._0_4_ = (SurfaceAnim *)((*param_2 - *param_5) * param_1_00);
  param_1_00 = (param_2[1] - param_5[1]) * param_1_00;
  if (((*(ulong *)param_1 >> 0x20 == 0x13) && (iVar18 != 0x263)) && (iVar18 != 0x1167)) {
    this = (ResourceManager *)GetResourceManager();
    uVar11 = GetApp();
    FUN_010edbf8(&local_b0,"game/seed.rttex",auStack_b8);
    App::GetSmartFileName(&local_a8,uVar11,&local_b0);
    this_00 = (SurfaceAnim *)ResourceManager::GetSurfaceAnim(this,(string *)&local_a8,false);
    if ((undefined8 *)(local_a8 + -0x18) != &DAT_016128d0) {
      piVar19 = (int *)(local_a8 + -8);
      do {
        iVar18 = *piVar19;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar19,0x10);
        if (bVar3) {
          *piVar19 = iVar18 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar18 < 1) {
        operator_delete((undefined8 *)(local_a8 + -0x18));
      }
    }
    if ((undefined8 *)(local_b0 + -0x18) != &DAT_016128d0) {
      piVar19 = (int *)(local_b0 + -8);
      do {
        iVar18 = *piVar19;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar19,0x10);
        if (bVar3) {
          *piVar19 = iVar18 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar18 < 1) {
        operator_delete((undefined8 *)(local_b0 + -0x18));
      }
    }
    if (*(int *)(this_00 + 0x5c) == 1) {
      SurfaceAnim::SetupAnimBySize(this_00,0x10,0x10);
      Surface::SetSmoothing((Surface *)this_00,false);
    }
    IVar14 = param_1[0x90];
    local_c0._0_4_ = (undefined4)pPVar23._0_4_;
    local_c0._4_4_ = (undefined4)pPVar23._0_4_;
    uVar7 = ColorCombine(*(uint *)(param_1 + 0x94),0xffffffff,1.0);
    local_c8._0_4_ = pSVar22._0_4_;
    local_c8._4_4_ = param_1_00;
    SurfaceAnim::BlitScaledAnim
              (pSVar22._0_4_,param_1_00,fVar21,this_00,IVar14,0,local_c0,1,uVar7,&local_c8,
               cVar1 != '\0',0,0,0);
    IVar14 = param_1[0x91];
    local_d0._0_4_ = (undefined4)pPVar23._0_4_;
    local_d0._4_4_ = (undefined4)pPVar23._0_4_;
    uVar6 = ColorCombine(*(uint *)(param_1 + 0x98),0xffffffff,0.6);
    puVar15 = local_d0;
    puVar17 = &local_d8;
    local_d8._0_4_ = pSVar22._0_4_;
    local_d8._4_4_ = param_1_00;
  }
  else {
    if ((*(int *)(param_1 + 0x28) == 6) && (*(int *)(param_1 + 0xc4) - 0x19U < 2)) {
      lVar9 = GetAvatarRenderer();
      local_e0 = (float)pPVar23._0_4_ * 16.0 + (float)pSVar22._0_4_;
      fStack_dc = (float)pPVar23._0_4_ * 32.0 + param_1_00;
      PetRenderer::RenderDinoIcon(pPVar23._0_4_,lVar9 + 0x10,*(undefined4 *)param_1,&local_e0,0);
      goto LAB_00bffd74;
    }
    pTVar10 = (TileSheetManager *)GetTileSheetManager();
    uVar11 = TileSheetManager::GetTileSheetByID(pTVar10,(ushort)*(undefined4 *)param_1,true);
    if (*(int *)(param_1 + 4) == 4) {
      local_a0 = 1;
      local_9c = 0x17;
    }
    iVar18 = *(int *)(param_1 + 0x28);
    if ((iVar18 == 0x1e) || (*(int *)param_1 == 0xc80)) {
      local_9c = local_9c + 1;
    }
    if (iVar18 == 0xe) {
      pGVar12 = (GameLogicComponent *)GetGameLogic();
      lVar13 = GameLogicComponent::GetLocalPlayer(pGVar12);
      if (lVar13 == 0) {
        uVar6 = 0xffffffff;
      }
      else {
        pGVar12 = (GameLogicComponent *)GetGameLogic();
        lVar13 = GameLogicComponent::GetLocalPlayer(pGVar12);
        uVar6 = AvatarData::GetSkinColor((AvatarData *)(lVar13 + 0x2d8));
        uVar6 = ColorCombine(uVar6,0xffffffff,1.0);
      }
      iVar18 = *(int *)(param_1 + 0x28);
    }
    else {
      uVar6 = 0xffffffff;
    }
    if (iVar18 == 0x24) {
      lVar13 = GetItemInfoManager();
                    /* catch() { ... } // from try @ 00bff2c0 with catch @ 00bffa58
                       catch() { ... } // from try @ 00bff338 with catch @ 00bffa58
                       catch() { ... } // from try @ 00bff394 with catch @ 00bffa58
                       catch() { ... } // from try @ 00bff3e4 with catch @ 00bffa58
                       catch() { ... } // from try @ 00bff444 with catch @ 00bffa58
                       catch() { ... } // from try @ 00bff4a4 with catch @ 00bffa58
                       catch() { ... } // from try @ 00bff50c with catch @ 00bffa58
                       catch() { ... } // from try @ 00bff620 with catch @ 00bffa58 */
                    /* catch() { ... } // from try @ 00bff3ac with catch @ 00bffa60 */
      uVar6 = *(uint *)(*(long *)(lVar13 + 8) + (long)*(int *)param_1 * 0x198 + 0x230);
      iVar18 = *(int *)(param_1 + 0x28);
    }
    if (iVar18 == 0x19) {
      for (fVar20 = *(float *)(lVar9 + 0x1978); 360.0 <= fVar20; fVar20 = fVar20 + -360.0) {
      }
                    /* catch() { ... } // from try @ 00bff29c with catch @ 00bffa9c */
                    /* catch() { ... } // from try @ 00bff2a8 with catch @ 00bffaa4 */
                    /* catch() { ... } // from try @ 00bff2d4 with catch @ 00bffaac */
      HSVToRGB(fVar20,1.0,1.0,aiStack_e8,&local_ec,&local_f0);
                    /* catch() { ... } // from try @ 00bff2e8 with catch @ 00bffab4 */
                    /* catch() { ... } // from try @ 00bff2f8 with catch @ 00bffabc */
      uVar6 = ColorCombine(local_ec * 0x10000 + aiStack_e8[0] * 0x100 + local_f0 * 0x1000000 | 0xff,
                           uVar6,1.0);
      iVar18 = *(int *)(param_1 + 0x28);
    }
    uVar16 = uVar6;
    if (iVar18 - 0x14U < 0x14) {
      if ((0xc0085U >> (ulong)(iVar18 - 0x14U & 0x1f) & 1) == 0) {
        if (iVar18 == 0x1a) {
                    /* catch() { ... } // from try @ 00bff340 with catch @ 00bffb14 */
                    /* catch() { ... } // from try @ 00bff354 with catch @ 00bffb1c */
          local_120._0_4_ = pSVar22._0_4_;
          local_120._4_4_ = param_1_00;
          local_118._0_4_ = (undefined4)pPVar23._0_4_;
          local_118._4_4_ = (undefined4)pPVar23._0_4_;
                    /* catch() { ... } // from try @ 00bff364 with catch @ 00bffb24 */
          SurfaceAnim::BlitScaledAnim
                    (pSVar22._0_4_,param_1_00,fVar21,uVar11,local_9c,local_a0 + 1,local_118,1,uVar6,
                     &local_120,cVar1 != '\0',0,0,0);
        }
        goto LAB_00bffb50;
      }
      lVar9 = GetItemInfoManager();
      iVar5 = local_9c;
      iVar18 = local_a0;
      lVar9 = *(long *)(lVar9 + 8) + (long)*(int *)param_1 * 0x198;
      local_f8._0_4_ = (undefined4)pPVar23._0_4_;
      local_f8._4_4_ = (undefined4)pPVar23._0_4_;
                    /* catch() { ... } // from try @ 00bff4ac with catch @ 00bffc1c */
                    /* catch() { ... } // from try @ 00bff4c0 with catch @ 00bffc24 */
      uVar7 = ColorCombine(*(uint *)(lVar9 + 0x22c),uVar6,1.0);
                    /* catch() { ... } // from try @ 00bff4d4 with catch @ 00bffc2c */
      local_100._0_4_ = pSVar22._0_4_;
      local_100._4_4_ = param_1_00;
      SurfaceAnim::BlitScaledAnim
                (pSVar22._0_4_,param_1_00,fVar21,uVar11,iVar5,iVar18,local_f8,1,uVar7,&local_100,
                 cVar1 != '\0',0,0,0);
                    /* catch() { ... } // from try @ 00bff544 with catch @ 00bffc74 */
                    /* catch() { ... } // from try @ 00bff558 with catch @ 00bffc7c */
      uVar8 = ColorCombine(*(uint *)(lVar9 + 0x230),uVar6,1.0);
                    /* catch() { ... } // from try @ 00bff56c with catch @ 00bffc84 */
                    /* catch() { ... } // from try @ 00bff580 with catch @ 00bffc8c */
      if (*(int *)(param_1 + 0x28) == 0x1b) {
        pGVar12 = (GameLogicComponent *)GetGameLogic();
                    /* catch() { ... } // from try @ 00bff588 with catch @ 00bffc94 */
        lVar9 = GameLogicComponent::GetLocalPlayer(pGVar12);
        if (lVar9 != 0) {
                    /* catch() { ... } // from try @ 00bff59c with catch @ 00bffc9c */
          pGVar12 = (GameLogicComponent *)GetGameLogic();
          lVar9 = GameLogicComponent::GetLocalPlayer(pGVar12);
                    /* catch() { ... } // from try @ 00bff5b0 with catch @ 00bffca4 */
          uVar8 = AvatarData::GetSkinColor((AvatarData *)(lVar9 + 0x2d8));
          uVar8 = ColorCombine(uVar8,uVar6,1.0);
        }
      }
      if ((*(uint *)(param_1 + 0x28) & 0xfffffffe) != 0x26) {
        uVar16 = uVar8;
      }
      puVar15 = local_108;
      puVar17 = &local_110;
      local_110._0_4_ = pSVar22._0_4_;
      local_110._4_4_ = param_1_00;
      local_108._0_4_ = (undefined4)pPVar23._0_4_;
      local_108._4_4_ = (undefined4)pPVar23._0_4_;
LAB_00bffd08:
      SurfaceAnim::BlitScaledAnim
                (pSVar22._0_4_,param_1_00,fVar21,uVar11,local_9c + 1,local_a0,puVar15,1,uVar16,
                 puVar17,cVar1 != '\0',0,0,0);
LAB_00bffd10:
      uVar8 = *(uint *)(param_1 + 4);
    }
    else {
LAB_00bffb50:
      local_130._0_4_ = pSVar22._0_4_;
      local_130._4_4_ = param_1_00;
      local_128._0_4_ = (undefined4)pPVar23._0_4_;
      local_128._4_4_ = (undefined4)pPVar23._0_4_;
                    /* catch() { ... } // from try @ 00bff3ec with catch @ 00bffb6c */
                    /* catch() { ... } // from try @ 00bff400 with catch @ 00bffb74 */
                    /* catch() { ... } // from try @ 00bff410 with catch @ 00bffb7c */
      SurfaceAnim::BlitScaledAnim
                (pSVar22._0_4_,param_1_00,fVar21,uVar11,local_9c,local_a0,local_128,1,uVar6,
                 &local_130,cVar1 != '\0',0,0,0);
      uVar8 = *(uint *)(param_1 + 4);
      if (uVar8 == 0x14) {
        if ((*(int *)(param_1 + 0x8c) == 6) && (((byte)param_1[0x43] >> 5 & 1) != 0)) {
                    /* catch() { ... } // from try @ 00bff460 with catch @ 00bffbcc */
          puVar15 = local_138;
                    /* catch() { ... } // from try @ 00bff474 with catch @ 00bffbd4 */
          puVar17 = &local_140;
          local_140._0_4_ = pSVar22._0_4_;
          local_140._4_4_ = param_1_00;
          local_138._0_4_ = (undefined4)pPVar23._0_4_;
          local_138._4_4_ = (undefined4)pPVar23._0_4_;
          goto LAB_00bffd08;
        }
        goto LAB_00bffd10;
      }
    }
    if ((uVar8 | 2) != 0x47) goto LAB_00bffd74;
    pTVar10 = (TileSheetManager *)GetTileSheetManager();
    this_00 = (SurfaceAnim *)TileSheetManager::GetTileSheetByID(pTVar10,0xcbc,false);
    IVar14 = (ItemInfo)0xc;
    puVar15 = local_148;
    puVar17 = &local_150;
    local_150._0_4_ = pSVar22._0_4_;
    local_150._4_4_ = param_1_00;
    local_148._0_4_ = (undefined4)pPVar23._0_4_;
    local_148._4_4_ = (undefined4)pPVar23._0_4_;
  }
  SurfaceAnim::BlitScaledAnim
            (pSVar22._0_4_,param_1_00,fVar21,this_00,IVar14,1,puVar15,1,uVar6,puVar17,cVar1 != '\0',
             0,0,0);
LAB_00bffd74:
  if (lVar4 != local_98) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
  return;
}

