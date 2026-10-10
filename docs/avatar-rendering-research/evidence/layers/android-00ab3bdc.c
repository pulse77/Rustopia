
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* AvatarRenderer::RenderPants(float, float, int, int, int, bool, int) */

void __thiscall
AvatarRenderer::RenderPants
          (AvatarRenderer *this,float param_1,float param_2,int param_3,int param_4,int param_5,
          bool param_6,int param_7)

{
  uint uVar1;
  uint uVar2;
  uint uVar3;
  TileSheetManager *this_00;
  undefined8 uVar4;
  AvatarRenderData *this_01;
  ulong uVar5;
  undefined8 uVar6;
  ItemInfoManager *this_02;
  ushort uVar7;
  float *pfVar8;
  int *piVar9;
  long lVar10;
  ulong uVar11;
  long *plVar12;
  undefined8 *puVar13;
  ulong uVar14;
  long lVar15;
  undefined8 *puVar16;
  long lVar17;
  int iVar18;
  undefined4 in_register_00005004;
  undefined4 in_register_00005024;
  float fVar19;
  int *piVar20;
  float local_f0;
  float local_ec;
  int local_e8 [3];
  undefined4 local_dc;
  float local_d8;
  float local_d4;
  int local_d0 [3];
  undefined4 local_c4;
  float local_c0;
  float local_bc;
  undefined8 local_b8;
  undefined4 local_b0;
  undefined4 local_ac;
  float local_a8;
  float local_a4;
  int local_a0 [3];
  undefined4 local_94;
  float local_90;
  float local_8c;
  long local_88;
  
  lVar15 = ___stack_chk_guard;
  local_88 = ___stack_chk_guard;
  uVar11 = (ulong)(uint)param_5;
  uVar14 = (ulong)(uint)param_3;
  uVar2 = AvatarRenderData::GetRenderObjectFlags(*(AvatarRenderData **)(this + 8));
  if ((((uVar2 >> 1 & 1) != 0) || (lVar10 = *(long *)(this + 8), *(char *)(lVar10 + 0x127e) != '\0')
      ) || ((*(byte *)(lVar10 + 0x1246) & 1) != 0)) goto LAB_00ab4584;
  puVar13 = *(undefined8 **)(lVar10 + 0x1608);
  puVar16 = *(undefined8 **)(lVar10 + 0x1610);
  if (puVar13 != puVar16) {
    uVar2 = 0;
    do {
      if ((param_3 != 0) && (plVar12 = (long *)*puVar13, *(int *)((long)plVar12 + 0x1c) == param_3))
      {
                    /* catch() { ... } // from try @ 00ab3b68 with catch @ 00ab3c88 */
        (**(code **)(*plVar12 + 0xa0))
                  (CONCAT44(in_register_00005004,param_1),CONCAT44(in_register_00005024,param_2),
                   plVar12,uVar14,param_4,uVar11,param_6,param_7);
        uVar3 = (**(code **)(*plVar12 + 0x140))(plVar12,2);
        uVar2 = uVar2 | uVar3;
      }
      puVar13 = puVar13 + 1;
    } while (puVar16 != puVar13);
                    /* catch() { ... } // from try @ 00ab3a84 with catch @ 00ab3cd8 */
    lVar15 = ___stack_chk_guard;
    if ((uVar2 & 1) != 0) goto LAB_00ab4584;
  }
  this_00 = (TileSheetManager *)GetTileSheetManager();
  uVar4 = TileSheetManager::GetTileSheetByID(this_00,(ushort)param_3,false);
  lVar10 = GetItemInfoManager();
  lVar17 = *(long *)(lVar10 + 8) + (long)param_3 * 0x198;
  uVar2 = param_4;
                    /* catch() { ... } // from try @ 00ab3b3c with catch @ 00ab3d2c */
  if ((0xe0 < (param_4 & 0xffU)) && (*(int *)(lVar17 + 0x28) == 0x19)) {
                    /* catch() { ... } // from try @ 00ab3b50 with catch @ 00ab3d34 */
    if (lVar17 == 0) {
      fVar19 = 0.0;
    }
    else {
                    /* catch() { ... } // from try @ 00ab3af8 with catch @ 00ab3d40 */
      fVar19 = (float)(int)(float)*(int *)(*(long *)(lVar10 + 8) + (long)param_3 * 0x198 + 0xc4) *
               0.1;
    }
    lVar10 = GetWorldRenderer();
    for (fVar19 = fVar19 * *(float *)(lVar10 + 0x1978) * 0.05; 360.0 <= fVar19;
        fVar19 = fVar19 + -360.0) {
                    /* catch() { ... } // from try @ 00ab3a6c with catch @ 00ab3d98 */
    }
                    /* catch() { ... } // from try @ 00ab3ae0 with catch @ 00ab3da0 */
    HSVToRGB(fVar19,1.0,1.0,(int *)&local_90,local_a0 + 2,local_a0);
    uVar2 = ColorCombine(local_a0[2] * 0x10000 + (int)local_90 * 0x100 + local_a0[0] * 0x1000000 |
                         0xff,param_4,1.0);
                    /* try { // try from 00ab3de4 to 00bb3e37 has its CatchHandler @ 00ab3de4
                       catch() { ... } // from try @ 00ab3de4 with catch @ 00ab3de4
                       catch() { ... } // from try @ 00ab3ee4 with catch @ 00ab3de4
                       catch() { ... } // from try @ 00ab3f0c with catch @ 00ab3de4
                       catch() { ... } // from try @ 00ab3f68 with catch @ 00ab3de4 */
  }
  this_01 = *(AvatarRenderData **)(this + 8);
  if ((0xe0 < (uVar2 & 0xff)) && (*(int *)(this_01 + 0x15ec) != 0)) {
    uVar2 = *(uint *)(this_01 + 0x15f4);
  }
  lVar10 = AvatarRenderData::GetClothingItems(this_01);
  uVar5 = IsMotorcycle((uint)*(ushort *)(lVar10 + 6));
  local_f0 = param_2;
  local_ec = param_1;
                    /* try { // try from 00ab3e38 to 00bb3e4b has its CatchHandler @ 00ab4168 */
                    /* try { // try from 00ab3e50 to 00bb3e6f has its CatchHandler @ 00ab40a8 */
  if (((((uVar5 & 1) != 0) &&
       (lVar10 = AvatarRenderData::GetClothingItems(*(AvatarRenderData **)(this + 8)),
       *(short *)(lVar10 + 6) != 0x79e)) &&
      (lVar10 = AvatarRenderData::GetClothingItems(*(AvatarRenderData **)(this + 8)),
      *(short *)(lVar10 + 6) != 0x18e8)) &&
     (lVar10 = AvatarRenderData::GetClothingItems(*(AvatarRenderData **)(this + 8)),
     *(short *)(lVar10 + 6) != 0x1038)) {
    local_ec = param_1 - (float)(int)((uint)param_6 * -2 + 1);
    local_f0 = param_2 + 2.0;
  }
  iVar18 = *(int *)(lVar17 + 0x28);
  if ((iVar18 == 7) || (uVar3 = 0, iVar18 == 4)) {
                    /* try { // try from 00ab3eac to 00bb3ebf has its CatchHandler @ 00ab4170 */
    lVar10 = GetBaseApp();
    uVar3 = *(uint *)(lVar10 + 0x2ec) / 200 & 1;
  }
                    /* try { // try from 00ab3ec4 to 00bb3ee3 has its CatchHandler @ 00ab4110 */
  if (param_3 == 0xd88) {
    uVar14 = AvatarRenderData::ShoesAreOfType(*(AvatarRenderData **)(this + 8),0x1b54);
    if ((uVar14 & 1) != 0) {
      uVar14 = 0xd88;
                    /* try { // try from 00ab3ee4 to 00bb3f07 has its CatchHandler @ 00ab3de4 */
      goto LAB_00ab4198;
    }
    lVar10 = AvatarRenderData::GetClothingItems(*(AvatarRenderData **)(this + 8));
                    /* try { // try from 00ab3f34 to 00bb3f67 has its CatchHandler @ 00ab4054 */
    if (*(short *)(lVar10 + 6) == 0x1360) {
      uVar14 = 0xd88;
      goto LAB_00ab4198;
    }
    lVar10 = AvatarRenderData::GetClothingItems(*(AvatarRenderData **)(this + 8));
    if (*(short *)(lVar10 + 6) == 0x1458) {
      uVar14 = 0xd88;
      goto LAB_00ab4198;
    }
                    /* try { // try from 00ab3f68 to 00bb41b3 has its CatchHandler @ 00ab3de4 */
    lVar10 = AvatarRenderData::GetClothingItems(*(AvatarRenderData **)(this + 8));
    if (*(short *)(lVar10 + 6) == 0x1f3a) {
      uVar14 = 0xd88;
      goto LAB_00ab4198;
    }
    lVar10 = AvatarRenderData::GetClothingItems(*(AvatarRenderData **)(this + 8));
    if (*(short *)(lVar10 + 6) == 0x15c8) {
      uVar14 = 0xd88;
      goto LAB_00ab4198;
    }
    lVar10 = AvatarRenderData::GetClothingItems(*(AvatarRenderData **)(this + 8));
    if (*(short *)(lVar10 + 6) == 0x15a8) {
      uVar14 = 0xd88;
      goto LAB_00ab4198;
    }
    lVar10 = AvatarRenderData::GetClothingItems(*(AvatarRenderData **)(this + 8));
    if (*(short *)(lVar10 + 6) == 0x15b2) {
      uVar14 = 0xd88;
      goto LAB_00ab4198;
    }
    lVar10 = AvatarRenderData::GetClothingItems(*(AvatarRenderData **)(this + 8));
    if (*(short *)(lVar10 + 6) == 0x15b6) {
      uVar14 = 0xd88;
      goto LAB_00ab4198;
    }
    lVar10 = AvatarRenderData::GetClothingItems(*(AvatarRenderData **)(this + 8));
    if (*(short *)(lVar10 + 6) == 0x15ba) {
      uVar14 = 0xd88;
      goto LAB_00ab4198;
    }
    lVar10 = AvatarRenderData::GetClothingItems(*(AvatarRenderData **)(this + 8));
    if (*(short *)(lVar10 + 6) == 0x1eee) {
      uVar14 = 0xd88;
      goto LAB_00ab4198;
    }
    lVar10 = AvatarRenderData::GetClothingItems(*(AvatarRenderData **)(this + 8));
                    /* catch() { ... } // from try @ 00ab3f34 with catch @ 00ab4054 */
    if (*(short *)(lVar10 + 6) == 0x15ce) {
      uVar14 = 0xd88;
      goto LAB_00ab4198;
    }
    lVar10 = AvatarRenderData::GetClothingItems(*(AvatarRenderData **)(this + 8));
    if (*(short *)(lVar10 + 6) == 0x1be8) {
      uVar14 = 0xd88;
      goto LAB_00ab4198;
    }
    lVar10 = AvatarRenderData::GetClothingItems(*(AvatarRenderData **)(this + 8));
    if (*(short *)(lVar10 + 6) == 0x15be) {
      uVar14 = 0xd88;
      goto LAB_00ab4198;
    }
                    /* catch() { ... } // from try @ 00ab3e50 with catch @ 00ab40a8 */
    lVar10 = AvatarRenderData::GetClothingItems(*(AvatarRenderData **)(this + 8));
    if (*(short *)(lVar10 + 6) == 0x15ba) {
      uVar14 = 0xd88;
      goto LAB_00ab4198;
    }
    lVar10 = AvatarRenderData::GetClothingItems(*(AvatarRenderData **)(this + 8));
    if (*(short *)(lVar10 + 6) == 0x1d5e) {
      uVar14 = 0xd88;
      goto LAB_00ab4198;
    }
    lVar10 = AvatarRenderData::GetClothingItems(*(AvatarRenderData **)(this + 8));
    if (*(short *)(lVar10 + 6) == 0x1d6a) {
                    /* catch() { ... } // from try @ 00ab3f08 with catch @ 00ab40fc */
      uVar14 = 0xd88;
      goto LAB_00ab4198;
    }
                    /* catch() { ... } // from try @ 00ab3f1c with catch @ 00ab4104 */
    lVar10 = AvatarRenderData::GetClothingItems(*(AvatarRenderData **)(this + 8));
                    /* catch() { ... } // from try @ 00ab3ec4 with catch @ 00ab4110 */
    if (*(short *)(lVar10 + 6) == 0x1e4c) {
      uVar14 = 0xd88;
      goto LAB_00ab4198;
    }
    lVar10 = AvatarRenderData::GetClothingItems(*(AvatarRenderData **)(this + 8));
    if (*(short *)(lVar10 + 6) == 0x212e) {
      uVar14 = 0xd88;
      goto LAB_00ab4198;
    }
    lVar10 = AvatarRenderData::GetClothingItems(*(AvatarRenderData **)(this + 8));
    if (*(short *)(lVar10 + 6) == 0x1e52) {
      uVar14 = 0xd88;
      goto LAB_00ab4198;
    }
                    /* catch() { ... } // from try @ 00ab3e38 with catch @ 00ab4168 */
    lVar10 = AvatarRenderData::GetClothingItems(*(AvatarRenderData **)(this + 8));
                    /* catch() { ... } // from try @ 00ab3eac with catch @ 00ab4170 */
    if ((0x102 < *(ushort *)(lVar10 + 6) >> 5) &&
       (lVar10 = AvatarRenderData::GetClothingItems(*(AvatarRenderData **)(this + 8)),
       *(ushort *)(lVar10 + 6) < 0x2067)) {
      uVar14 = 0xd88;
      goto LAB_00ab4198;
    }
                    /* try { // try from 00ab43dc to 00bb4407 has its CatchHandler @ 00ab41b4 */
    if (ABS(*(float *)(*(long *)(this + 8) + 0x1258)) <= 10.0) {
      iVar18 = 0xd88;
    }
    else {
      lVar10 = GetBaseApp();
      if (((ulong)*(uint *)(lVar10 + 0x2ec) / 200 & 1) != 0) {
        uVar3 = 1;
      }
      iVar18 = 0xd88;
                    /* try { // try from 00ab4408 to 00bb441b has its CatchHandler @ 00ab480c */
    }
LAB_00ab4410:
                    /* try { // try from 00ab441c to 00bb444b has its CatchHandler @ 00ab46f8 */
    uVar1 = *(int *)(lVar17 + 0x28) - 0x14;
    if (((uVar1 < 0x14) && (0xe0 < (uVar2 & 0xff))) &&
       ((0xc0085U >> (ulong)(uVar1 & 0x1f) & 1) != 0)) {
      lVar10 = GetItemInfoManager();
                    /* try { // try from 00ab444c to 00bb48bf has its CatchHandler @ 00ab41b4 */
      lVar10 = *(long *)(lVar10 + 8) + (long)iVar18 * 0x198;
      uVar11 = lVar10 + 0x198;
      uVar2 = ColorCombine(*(uint *)(lVar10 + 0x22c),param_4,1.0);
    }
    uVar6 = GetCamera();
    local_a8 = local_ec;
    local_a4 = local_f0;
    local_b0 = *(undefined4 *)(this + 0x48);
    local_ac = *(undefined4 *)(this + 0x4c);
    local_b8 = 0;
    WorldCamera::RenderWithCameraAnim
              ((WorldCamera *)0x0,uVar6,uVar4,uVar3 + (*(ushort *)(lVar17 + 0x30) & 0xff),
               *(ushort *)(lVar17 + 0x30) >> 8,&local_a8,&local_b0,2,uVar2,&local_b8,param_6,0);
    uVar1 = *(int *)(lVar17 + 0x28) - 0x14;
    if (((0x13 < uVar1) || ((uVar2 & 0xff) < 0xe1)) ||
       ((0xc0085U >> (ulong)(uVar1 & 0x1f) & 1) == 0)) goto LAB_00ab4584;
    uVar11 = ColorCombine(*(uint *)(uVar11 + 0x98),param_4,1.0);
    uVar11 = uVar11 & 0xffffffff;
    uVar6 = GetCamera();
    local_c0 = local_ec;
    uVar7 = *(ushort *)(lVar17 + 0x30) >> 8;
    local_bc = local_f0;
    local_d0[2] = *(int *)(this + 0x48);
    param_7 = uVar3 + (*(ushort *)(lVar17 + 0x30) & 0xff) + 1;
    pfVar8 = &local_c0;
    piVar9 = local_d0 + 2;
    local_c4 = *(undefined4 *)(this + 0x4c);
    local_d0[0] = 0;
    local_d0[1] = 0;
    piVar20 = local_d0;
  }
  else {
    if ((param_3 - 0x714U < 9) && ((ulong)*(byte *)(*(long *)(this + 8) + 0x1374) != 0xff)) {
                    /* try { // try from 00ab3f08 to 00bb3f0b has its CatchHandler @ 00ab40fc */
                    /* try { // try from 00ab3f0c to 00bb3f1b has its CatchHandler @ 00ab3de4 */
      uVar14 = (ulong)*(byte *)(*(long *)(this + 8) + 0x1374) * 2 + 0x714;
      lVar10 = GetItemInfoManager();
                    /* try { // try from 00ab3f1c to 00bb3f2f has its CatchHandler @ 00ab4104 */
      lVar17 = *(long *)(lVar10 + 8) + uVar14 * 0x198;
    }
LAB_00ab4198:
    iVar18 = (int)uVar14;
    if (param_7 == -1) {
      if (iVar18 == 0) goto LAB_00ab4584;
      goto LAB_00ab4410;
    }
    lVar10 = *(long *)(this + 8);
    if (param_7 < 2) {
      if (((iVar18 == 0) && ((*(byte *)(lVar10 + 0x1244) >> 2 & 1) != 0)) ||
         (*(char *)(lVar10 + 0x1287) != '\0')) goto LAB_00ab4584;
      if (param_5 == 0) {
        uVar11 = (ulong)*(uint *)(this + 0x38);
      }
      this_02 = (ItemInfoManager *)GetItemInfoManager();
      lVar10 = AvatarRenderData::GetClothingItems(*(AvatarRenderData **)(this + 8));
                    /* try { // try from 00ab4288 to 00bb429b has its CatchHandler @ 00ab4734 */
      lVar10 = ItemInfoManager::GetItemByIDSafe(this_02,(uint)*(ushort *)(lVar10 + 4));
                    /* try { // try from 00ab429c to 00bb42ab has its CatchHandler @ 00ab4740 */
      if ((lVar10 != 0) && (*(int *)(lVar10 + 0x28) == 0x19)) {
        iVar18 = *(int *)(lVar10 + 0xc4);
                    /* try { // try from 00ab42ac to 00bb42bf has its CatchHandler @ 00ab47a0 */
        lVar10 = GetWorldRenderer();
                    /* try { // try from 00ab42c0 to 00bb4313 has its CatchHandler @ 00ab41b4 */
        for (fVar19 = (float)(int)(float)iVar18 * 0.1 * *(float *)(lVar10 + 0x1978) * 0.05;
            360.0 <= fVar19; fVar19 = fVar19 + -360.0) {
        }
        HSVToRGB(fVar19,1.0,1.0,(int *)&local_90,local_a0 + 2,local_a0);
                    /* try { // try from 00ab4314 to 00bb4327 has its CatchHandler @ 00ab46d8 */
                    /* try { // try from 00ab432c to 00bb434b has its CatchHandler @ 00ab4648 */
        uVar11 = ColorCombine(local_a0[2] * 0x10000 + (int)local_90 * 0x100 +
                              local_a0[0] * 0x1000000 | 0xff,(uint)uVar11,1.0);
        uVar11 = uVar11 & 0xffffffff;
      }
      uVar14 = AvatarRenderData::ShoesAreOfType(*(AvatarRenderData **)(this + 8),0x1b54);
                    /* try { // try from 00ab434c to 00bb436f has its CatchHandler @ 00ab41b4 */
                    /* try { // try from 00ab4370 to 00bb4373 has its CatchHandler @ 00ab46e0 */
                    /* try { // try from 00ab4374 to 00bb438b has its CatchHandler @ 00ab41b4 */
      if ((((uVar14 & 1) != 0) ||
          (uVar14 = AvatarRenderData::ShoesAreOfType(*(AvatarRenderData **)(this + 8),0x1be8),
          (uVar14 & 1) != 0)) ||
         (uVar14 = AvatarRenderData::ShoesAreOfType(*(AvatarRenderData **)(this + 8),0x1eee),
         (uVar14 & 1) != 0)) goto LAB_00ab4584;
      uVar6 = GetCamera();
      local_90 = local_ec;
      uVar4 = *(undefined8 *)(this + 0xa0);
      uVar7 = 0;
                    /* try { // try from 00ab438c to 00bb439f has its CatchHandler @ 00ab46f4 */
      piVar20 = local_a0;
      local_8c = local_f0;
      pfVar8 = &local_90;
      piVar9 = local_a0 + 2;
                    /* try { // try from 00ab43a4 to 00bb43db has its CatchHandler @ 00ab469c */
      local_a0[2] = *(int *)(this + 0x48);
      local_94 = *(undefined4 *)(this + 0x4c);
      local_a0[0] = 0;
      local_a0[1] = 0;
    }
    else {
                    /* try { // try from 00ab41b4 to 00bb4203 has its CatchHandler @ 00ab41b4
                       catch() { ... } // from try @ 00ab41b4 with catch @ 00ab41b4
                       catch() { ... } // from try @ 00ab42c0 with catch @ 00ab41b4
                       catch() { ... } // from try @ 00ab434c with catch @ 00ab41b4
                       catch() { ... } // from try @ 00ab4374 with catch @ 00ab41b4
                       catch() { ... } // from try @ 00ab43dc with catch @ 00ab41b4
                       catch() { ... } // from try @ 00ab444c with catch @ 00ab41b4 */
      if (((iVar18 == 0) && ((*(byte *)(lVar10 + 0x1244) >> 2 & 1) != 0)) ||
         (*(char *)(lVar10 + 0x1287) != '\0')) goto LAB_00ab4584;
      if (param_5 == 0) {
        uVar11 = (ulong)*(uint *)(this + 0x38);
      }
      fVar19 = *(float *)(this + 0x4c);
      uVar6 = GetCamera();
      uVar4 = *(undefined8 *)(this + 0xa8);
      piVar20 = local_e8;
      local_d8 = local_ec;
      local_e8[2] = *(int *)(this + 0x48);
                    /* try { // try from 00ab4204 to 00bb4217 has its CatchHandler @ 00ab4730 */
      uVar7 = 1;
      pfVar8 = &local_d8;
      local_dc = *(undefined4 *)(this + 0x4c);
      local_e8[0] = 0;
      local_e8[1] = 0;
                    /* try { // try from 00ab4218 to 00bb4227 has its CatchHandler @ 00ab4738 */
      piVar9 = local_e8 + 2;
                    /* try { // try from 00ab4228 to 00bb423b has its CatchHandler @ 00ab4748 */
      local_d4 = local_f0 + fVar19 * 8.0;
    }
  }
  WorldCamera::RenderWithCameraAnim
            ((WorldCamera *)0x0,uVar6,uVar4,param_7,uVar7,pfVar8,piVar9,2,uVar11,piVar20,param_6,0);
LAB_00ab4584:
  if (lVar15 == local_88) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}


