/* 5.43 excerpts (private PDB-named decompile, references/growtopia-5.43-usable/code/game). Line numbers refer to those files. */

/* TileSheetManager.c:83 GetTileSheetByID 140ab5130; :151 LoadTileSheetByID 140ab5260 (frame size) */
code_r0x000140ab5498:
  if ((param_1 == 0x139c) || (param_1 == 0x2072)) {
    pSVar7 = (this->m_tileSheets)._Mypair._Myval2._Myfirst[param_1];
    puVar8 = (pSVar7->field0_0x0).vfptr;
    uVar10 = 0x40;
LAB_140ab54e3:
    uVar11 = uVar10;
  }
  else {
    pSVar7 = (this->m_tileSheets)._Mypair._Myval2._Myfirst[param_1];
    puVar8 = (pSVar7->field0_0x0).vfptr;
    if ((pIVar3->m_flags2 & 0x10000) == 0) {
      uVar10 = 0x20;
      goto LAB_140ab54e3;
    }
    uVar10 = 0x40;
    uVar11 = 0x20;
  }
  (**(code **)(puVar8 + 0x58))(pSVar7,uVar10,uVar11);

/* TileSheetManager.c LoadTileSheetByIDIcon 140ab5590: "game/" + base + "_icon" + "." + ext; if missing, reuse main sheet; SetupAnimBySize(32,32) */
  /* line 449: */
                                  (<lambda_65e615be2a453ca0576c979606f46740>)0x0,"_icon",5);
  /* lines 580-606: */
  bVar5 = FileExists((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)&_Stack_68);
  if (bVar5) {
    ppSVar2 = (this->m_tileSheets)._Mypair._Myval2._Myfirst;
    this_02 = GetResourceManager();
    pSVar12 = ResourceManager::GetSurfaceAnim
                        (this_02,(basic_string<char,std::char_traits<char>,std::allocator<char>_> *)&_Stack_68,false);
    ppSVar2[(longlong)(int)(uint)param_1 + 1] = pSVar12;
  }
  ppSVar3 = (this->m_tileSheets)._Mypair._Myval2._Myfirst;
  ppSVar2 = ppSVar3 + (ulonglong)param_1 + 1;
  pSVar12 = *ppSVar2;
  if (pSVar12 == (SurfaceAnim *)0x0) {
    *ppSVar2 = ppSVar3[param_1];
  }
  else {
    Surface::SetSmoothing(&pSVar12->field0_0x0,false);
    switch(pIVar6->m_imageStorage) {
    case ITEM_IMAGE_STORAGE_SINGLE_FRAME_IN_TILESHEET:
    case ITEM_IMAGE_STORAGE_SMART_EDGE:
    case ITEM_IMAGE_STORAGE_SMART_EDGE_HORIZ:
    case ITEM_IMAGE_STORAGE_SMART_CLING:
    case ITEM_IMAGE_STORAGE_SMART_EDGE_OUTER:
    case ITEM_IMAGE_STORAGE_RANDOM:
    case ITEM_IMAGE_STORAGE_SMART_EDGE_VERT:
    case ITEM_IMAGE_STORAGE_SMART_EDGE_HORIZ_CAVE:
    case ITEM_IMAGE_STORAGE_SMART_CLING2:
    case ITEM_IMAGE_STORAGE_SMART_EDGE_DIAGON:

/* AvatarRenderData.c:7815 CalculateDefaultHandSpotRoot 140a28ef0 */
AvatarRenderData::CalculateDefaultHandSpotRoot
          (CL_Vec2<float> *return_ptr,float param_2,float param_3,CL_Vec2<float> *param_4,bool param_5)

{
  float fVar1;
  
  fVar1 = (param_4->field1_0x4).y;
  (return_ptr->field0_0x0).x = (param_2 - (param_4->field0_0x0).x * 7.0) + (param_4->field0_0x0).x * 14.0 * (float)param_5;
  (return_ptr->field1_0x4).y = param_3 - fVar1 * 14.0;
  return return_ptr;
}

/* AvatarRenderer.c:6534-6548 RenderArmAndSleeve 140a78530: arm at the same root, UPPER_CENTER, +-arm2Angle, pivot (0,1) */
  undefined4 uStack_104;
  ItemInfo *pIStack_100;
  HSLchange HStack_f8;
  ulonglong uStack_a8;
  
  uStack_a8 = __security_cookie ^ (ulonglong)auStackY_198;
  HSLchange::HSLchange(&HStack_f8,this,this->m_pRenderData);
  HSLchange::Enable(&HStack_f8);
  pSVar7 = AvatarRenderer::GetArmToRender(this);
  if (pSVar7 != (SurfaceAnim *)0x0) {
    fStack_11c = param_2 - (this->m_localScale).field1_0x4.y * 14.0;
    fVar1 = (this->m_localScale).field0_0x0.x;
    CStack_120.x = (param_1 - fVar1 * 7.0) + fVar1 * 14.0 * (float)param_5;
    CStack_108.x = 0.0;
    uStack_104 = 0x3f800000;

/* AvatarRenderer.c:11262-11310 RenderFrontArm 140a80e80: arm+sleeve first, punch-type hides, then item sheet, long-hand branch */
    if (((uint)this->m_pRenderData->m_charFlags >> 2 & 1) == 0) {
      CStack_254.y = CStack_244.y;
      CStack_258.x = CStack_248.x;
      AvatarRenderer::RenderArmAndSleeve(this,param_1,param_2,param_5,param_6,param_7,(CL_Vec2<float> *)&CStack_258);
    }
    if ((aaStack_23c[0] != (allocator<CL_Vec2<int>_>)0x0) &&
       (((((param_4 == 0x3740 || (param_4 == 0x29da)) || (param_4 == 0x2b6e)) || ((param_4 == 0x2fd6 || (param_4 == 0x2fd8)))) ||
        (param_4 == 0x370c)))) goto LAB_140a84b26;
    if (this->m_pRenderData->action == '\b') {
      eVar5 = this->m_pRenderData->m_punchType;
      if (((eVar5 < PUNCH_TYPE_PET_DIAMONDS) && ((0x2800008000U >> ((longlong)(int)eVar5 & 0x3fU) & 1) != 0)) ||
         (eVar5 == PUNCH_TYPE_THROW_WEAPON)) goto LAB_140a84b26;
      if (eVar5 == PUNCH_TYPE_THROW_BALL) {
        if (param_4 != 0xb5a) goto LAB_140a84b26;
        pAVar18 = this->m_pRenderData;
      }
      else {
        if (((eVar5 == PUNCH_TYPE_THROW_BALL_THRUST) || (eVar5 == PUNCH_TYPE_THROW_BEACHBALL)) ||
           ((eVar5 == PUNCH_TYPE_BLADE_LAUNCH && ((param_4 != 0xc8e && (param_4 != 0x23ea)))))) goto LAB_140a84b26;
        pAVar18 = this->m_pRenderData;
        if (((pAVar18->m_punchType == PUNCH_TYPE_HAMMER_MJOLLNIR) && (param_4 == 0x1de2)) ||
           ((pAVar18->m_punchType == PUNCH_TYPE_DATEMASTERS_BLING && (param_4 == 0x247e)))) goto LAB_140a84b26;
      }
      if (pAVar18->m_LastOnPunchStartOverridePunchType == PUNCH_TYPE_CUSTOMIZED_PUNCH_FROM_HAND) {
        pIVar33 = GetItemInfoManager();
        pCVar19 = ItemInfoManager::GetCustomizedPunchInfo(pIVar33,param_4);
        if (pCVar19->RFA_HIDEITEM != false) goto LAB_140a84b26;
      }
    }
    if (!bVar10) goto LAB_140a84b26;
    pTVar31 = GetTileSheetManager();
    _CStack_260 = (CL_Vec2<float>)TileSheetManager::GetTileSheetByID(pTVar31,(ushort)param_4,false);
    pIVar33 = GetItemInfoManager();
    pIVar34 = ItemInfoManager::GetItemByIDVerySafe(pIVar33,param_4);
    if ((pIVar34->m_flags2 & 0x10000) != 0) {
      eStack_268 = ALIGNMENT_CENTER;
      CStack_270.x = 0.0;
      CStack_26c.y = 0.0;
      CStack_250.x = param_1;
      CStack_24c.y = param_2;
      pCVar20 = AvatarRenderData::CalculateRenderFrontArmHandSpotForLongHandItem
                          (&CStack_210,(CL_Vec2<float> *)&CStack_250,(CL_Vec2<float> *)&CStack_270,&this->m_localScale,param_7,
                           param_3);
      CStack_230.x = (pCVar20->field0_0x0).x;
      CStack_22c.y = (pCVar20->field1_0x4).y;
    }
    uVar43 = 0;
    if (pIVar34->m_visualEffect == TILE_VISUAL_EFFECT_PETANIM) {
LAB_140a827ef:
      pBVar21 = GetBaseApp();
      uVar43 = (pBVar21->m_gameTimer).m_timeMS / 200;
LAB_140a82809:
      uVar43 = uVar43 & 1;
    }
    else if (pIVar34->m_visualEffect == TILE_VISUAL_EFFECT_ANIM) {
      if (pIVar34->m_effectTimeMS == 0) goto LAB_140a827ef;
      pBVar21 = GetBaseApp();
      uVar43 = (pBVar21->m_gameTimer).m_timeMS / (uint)pIVar34->m_effectTimeMS;
      goto LAB_140a82809;
    }
    if ((this->m_pRenderData->action == '\b') && ((param_4 == 0xac4 || (param_4 == 0xaf2)))) {
      param_1 = param_1 + (float)(int)((uint)param_7 * 8 + -4);
      param_2 = param_2 + -12.0;
      CStack_218.x = param_1;
      pCVar20 = AvatarRenderData::CalculateDefaultHandSpotRoot(&CStack_210,param_1,param_2,&this->m_localScale,param_7);
      CStack_230.x = (pCVar20->field0_0x0).x;
      CStack_22c.y = (pCVar20->field1_0x4).y;
      fVar49 = 0.0;
    }

/* AvatarRenderer.c:11727-11745 generic draw */
              }
            }
            CStack_26c.y = CVar52.y;
            CStack_270.x = CVar53.x;
            CStack_254.y = CStack_244.y;
            CStack_258.x = CStack_248.x;
            CStack_238.x = 0.0;
            CStack_234.y = 1.0;
            bVar1 = pIVar34->m_frameY;
            bVar2 = pIVar34->m_frameX;
            pWVar35 = GetCamera();
            CVar26 = _CStack_260;
            WorldCamera::RenderWithCameraAnim
                      (pWVar35,(SurfaceAnim *)_CStack_260,bVar2 + uVar43,(uint)bVar1,(CL_Vec2<float> *)&CStack_270,
                       (CL_Vec2<float> *)&CStack_258,eStack_268,uVar14,fVar56,(CL_Vec2<float> *)&CStack_238,param_7,false,0);
          }
          if (((pIVar34->m_visualEffect < TILE_VISUAL_EFFECT_TILTY) &&
              ((0xc008500000U >> ((longlong)(int)pIVar34->m_visualEffect & 0x3fU) & 1) != 0)) && (0xe0 < bVar36)) {
            pIVar33 = GetItemInfoManager();

/* ItemRendering.c:63-108 GetFramesFromItemInfo; :565-567 offhand +1 */
/* 140aa3670  size 188  GetFramesFromItemInfo
 * void __cdecl GetFramesFromItemInfo(ItemInfo * param_1, int * param_2, int * param_3)
 * source line 132 */
void __cdecl GetFramesFromItemInfo(ItemInfo *param_1,int *param_2,int *param_3)

{
  uint uVar1;
  
  if (param_1 == (ItemInfo *)0x0) {
    *param_2 = 0;
    *param_3 = 0;
    return;
  }
  switch(param_1->m_imageStorage) {
  case ITEM_IMAGE_STORAGE_SINGLE_FRAME_IN_TILESHEET:
  case ITEM_IMAGE_STORAGE_RANDOM:
    *param_2 = (uint)param_1->m_frameX;
    uVar1 = (uint)param_1->m_frameY;
    break;
  case ITEM_IMAGE_STORAGE_SMART_EDGE:
  case ITEM_IMAGE_STORAGE_SMART_EDGE_OUTER:
    *param_2 = param_1->m_frameX + 4;
    uVar1 = param_1->m_frameY + 1;
    break;
  case ITEM_IMAGE_STORAGE_SMART_EDGE_HORIZ:
  case ITEM_IMAGE_STORAGE_SMART_EDGE_VERT:
  case ITEM_IMAGE_STORAGE_SMART_EDGE_HORIZ_CAVE:
  case ITEM_IMAGE_STORAGE_SMART_CLING2:
  case ITEM_IMAGE_STORAGE_SMART_EDGE_DIAGON:
    *param_2 = param_1->m_frameX + 3;
    uVar1 = (uint)param_1->m_frameY;
    break;
  case ITEM_IMAGE_STORAGE_SMART_CLING:
    *param_2 = param_1->m_frameX + 4;
    uVar1 = (uint)param_1->m_frameY;
    break;
  default:
    uVar1 = 0;
    *param_2 = 0;
  }
  *param_3 = uVar1;
  if ((param_1->m_type == ITEM_TYPE_CLOTHES) && (param_1->m_bodyPart == SHOES)) {
    *param_3 = uVar1 * 2;
  }
  return;
}
      uVar8 = GemsToIconFrame(auStack_150._0_4_);
    }
    if ((param_1->m_visualEffect == TILE_VISUAL_EFFECT_OFFHAND) || (param_1->m_itemID == 0xc80)) {
