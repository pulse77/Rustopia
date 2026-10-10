
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* AvatarRenderer::RenderArmAndSleeve(float, float, int, int, bool, CL_Vec2<float>) */

void __thiscall
AvatarRenderer::RenderArmAndSleeve
          (float param_1,float param_2,AvatarRenderer *this,undefined4 param_3,uint param_4,
          uint param_6,undefined4 *param_7)

{
  uint uVar1;
  int iVar2;
  int iVar3;
  byte bVar4;
  long lVar5;
  undefined4 uVar6;
  undefined8 uVar7;
  long lVar8;
  long lVar9;
  ulong uVar10;
  long lVar11;
  int iVar12;
  float fVar13;
  float fVar14;
  float fVar15;
  undefined8 local_108;
  undefined4 local_100;
  undefined4 local_fc;
  float local_f8;
  float fStack_f4;
  undefined8 local_f0;
  undefined4 local_e8;
  undefined4 local_e4;
  float local_e0;
  float fStack_dc;
  int local_d8 [4];
  undefined8 local_c8;
  undefined4 local_c0;
  undefined4 local_bc;
  float local_b8;
  float fStack_b4;
  int local_b0;
  uint local_ac;
  long local_a8;
  
  lVar5 = ___stack_chk_guard;
                    /* try { // try from 00ab0520 to 00bb0557 has its CatchHandler @ 00ab0520
                       catch() { ... } // from try @ 00ab0520 with catch @ 00ab0520
                       catch() { ... } // from try @ 00ab057c with catch @ 00ab0520
                       catch() { ... } // from try @ 00ab0600 with catch @ 00ab0520
                       catch() { ... } // from try @ 00ab0640 with catch @ 00ab0520
                       catch() { ... } // from try @ 00ab0674 with catch @ 00ab0520
                       catch() { ... } // from try @ 00ab06a8 with catch @ 00ab0520
                       catch() { ... } // from try @ 00ab06ec with catch @ 00ab0520
                       catch() { ... } // from try @ 00ab07cc with catch @ 00ab0520
                       catch() { ... } // from try @ 00ab0910 with catch @ 00ab0520
                       catch() { ... } // from try @ 00ab0ad4 with catch @ 00ab0520
                       catch() { ... } // from try @ 00ab0b38 with catch @ 00ab0520
                       catch() { ... } // from try @ 00ab0ce4 with catch @ 00ab0520
                       catch() { ... } // from try @ 00ab0d88 with catch @ 00ab0520
                       catch() { ... } // from try @ 00ab0ef0 with catch @ 00ab0520
                       catch() { ... } // from try @ 00ab0ff4 with catch @ 00ab0520
                       catch() { ... } // from try @ 00ab115c with catch @ 00ab0520
                       catch() { ... } // from try @ 00ab12bc with catch @ 00ab0520
                       catch() { ... } // from try @ 00ab14e8 with catch @ 00ab0520
                       catch() { ... } // from try @ 00ab1d08 with catch @ 00ab0520 */
                    /* try { // try from 00ab0558 to 00bb056b has its CatchHandler @ 00ab2598 */
  local_a8 = ___stack_chk_guard;
                    /* try { // try from 00ab056c to 00bb057b has its CatchHandler @ 00ab25a0 */
  uVar7 = GetCamera();
                    /* try { // try from 00ab057c to 00bb05df has its CatchHandler @ 00ab0520 */
  uVar1 = param_6 & 1;
  fVar15 = (float)uVar1;
  local_b8 = param_1 + *(float *)(this + 0x48) * -7.0 + fVar15 * *(float *)(this + 0x48) * 14.0;
  fStack_b4 = param_2 - *(float *)(this + 0x4c) * 14.0;
  local_c0 = *param_7;
  local_bc = param_7[1];
                    /* try { // try from 00ab05e0 to 00bb05eb has its CatchHandler @ 00ab2654 */
  fVar14 = (float)(int)(uVar1 * -2 + 1);
                    /* try { // try from 00ab05f0 to 00bb05ff has its CatchHandler @ 00ab265c */
  local_c8 = 0x3f80000000000000;
                    /* try { // try from 00ab0600 to 00bb062b has its CatchHandler @ 00ab0520 */
  WorldCamera::RenderWithCameraAnim
            ((WorldCamera *)(fVar14 * *(float *)(*(long *)(this + 8) + 0x12e8)),uVar7,
             *(undefined8 *)(this + 0x60),0,0,&local_b8,&local_c0,5,param_3,&local_c8,(char)uVar1,0)
  ;
  if ((0xe0 < (param_4 & 0xff)) &&
     (lVar8 = AvatarRenderData::GetClothingItems(*(AvatarRenderData **)(this + 8)),
     *(short *)(lVar8 + 2) != 0)) {
    lVar8 = GetItemInfoManager();
                    /* try { // try from 00ab062c to 00bb063f has its CatchHandler @ 00ab26a4 */
    lVar9 = AvatarRenderData::GetClothingItems(*(AvatarRenderData **)(this + 8));
    uVar10 = (ulong)*(ushort *)(lVar9 + 2);
                    /* try { // try from 00ab0640 to 00bb065f has its CatchHandler @ 00ab0520 */
    lVar9 = *(long *)(lVar8 + 8);
    iVar2 = *(int *)(lVar9 + uVar10 * 0x198 + 8);
    lVar8 = AvatarRenderData::GetClothingItems(*(AvatarRenderData **)(this + 8));
                    /* try { // try from 00ab0660 to 00bb0673 has its CatchHandler @ 00ab2714 */
    if (*(short *)(lVar8 + 2) == 0x13e0) {
                    /* try { // try from 00ab0674 to 00bb0693 has its CatchHandler @ 00ab0520 */
      if ((iVar2 == 1) || ((*(uint *)(*(long *)(this + 8) + 0x1244) & 0x10000) != 0))
      goto LAB_00ab0904;
    }
    else if (iVar2 == 1) goto LAB_00ab0904;
                    /* try { // try from 00ab0694 to 00bb06a7 has its CatchHandler @ 00ab278c */
    if (*(int *)(lVar9 + uVar10 * 0x198 + 0x28) == 0x19) {
                    /* try { // try from 00ab06a8 to 00bb06c7 has its CatchHandler @ 00ab0520 */
      iVar12 = *(int *)(lVar9 + uVar10 * 0x198 + 0xc4);
                    /* try { // try from 00ab06c8 to 00bb06db has its CatchHandler @ 00ab283c */
      lVar8 = GetWorldRenderer();
                    /* try { // try from 00ab06dc to 00bb06eb has its CatchHandler @ 00ab2844 */
                    /* try { // try from 00ab06ec to 00bb071b has its CatchHandler @ 00ab0520 */
      for (fVar13 = (float)(int)(float)iVar12 * 0.1 * *(float *)(lVar8 + 0x1978) * 0.05;
          360.0 <= fVar13; fVar13 = fVar13 + -360.0) {
      }
                    /* try { // try from 00ab071c to 00bb072f has its CatchHandler @ 00ab2908 */
      HSVToRGB(fVar13,1.0,1.0,local_d8,(int *)&local_ac,&local_b0);
                    /* try { // try from 00ab0730 to 00bb0743 has its CatchHandler @ 00ab2910 */
      param_4 = ColorCombine(local_ac * 0x10000 + local_d8[0] * 0x100 + local_b0 * 0x1000000 | 0xff,
                             param_4,1.0);
                    /* try { // try from 00ab0744 to 00bb0753 has its CatchHandler @ 00ab2918 */
    }
    lVar8 = GetItemInfoManager();
    lVar9 = AvatarRenderData::GetClothingItems(*(AvatarRenderData **)(this + 8));
    lVar11 = *(long *)(lVar8 + 8);
    lVar8 = (ulong)*(ushort *)(lVar9 + 2) + 1;
    local_ac = ColorCombine(*(uint *)(lVar11 + lVar8 * 0x198 + 0x94),param_4,1.0);
                    /* try { // try from 00ab0780 to 00bb07bf has its CatchHandler @ 00ab274c */
    lVar9 = AvatarRenderData::GetClothingItems(*(AvatarRenderData **)(this + 8));
    if ((*(short *)(lVar9 + 2) == 0x1aec) &&
       (((byte)(*(AvatarRenderData **)(this + 8))[0x1246] & 1) == 0)) {
      local_d8[0] = 0;
      local_d8[1] = 0;
      local_d8[2] = 0;
      SorcererTunicRenderObject::GetTunicColor
                (*(AvatarRenderData **)(this + 8),&local_ac,(CL_Vec3 *)local_d8);
    }
                    /* try { // try from 00ab07c0 to 00bb07cb has its CatchHandler @ 00ab29b0 */
    uVar7 = GetCamera();
                    /* try { // try from 00ab07cc to 00bb081f has its CatchHandler @ 00ab0520 */
    bVar4 = (byte)param_6 & 1;
    iVar12 = *(int *)(*(long *)(this + 0xe0) + 0x5c);
    local_e0 = param_1 + *(float *)(this + 0x48) * -7.0 + fVar15 * *(float *)(this + 0x48) * 14.0;
    fStack_dc = param_2 - *(float *)(this + 0x4c) * 14.0;
    local_e8 = *param_7;
    iVar3 = 0;
    if (iVar12 != 0) {
      iVar3 = iVar2 / iVar12;
    }
    local_e4 = param_7[1];
                    /* try { // try from 00ab0820 to 00bb0833 has its CatchHandler @ 00ab27c4 */
    local_f0 = 0x3f80000000000000;
    WorldCamera::RenderWithCameraAnim
              ((WorldCamera *)(fVar14 * *(float *)(*(long *)(this + 8) + 0x12e8)),uVar7,
               *(long *)(this + 0xe0),iVar2 - iVar3 * iVar12,iVar3,&local_e0,&local_e8,1,local_ac,
               &local_f0,bVar4,0);
    uVar10 = SleeveHasTwoColors(iVar2);
                    /* try { // try from 00ab0838 to 00bb084b has its CatchHandler @ 00ab26dc */
    if ((uVar10 & 1) != 0) {
      uVar7 = GetCamera();
      lVar9 = *(long *)(this + 0xe0);
                    /* try { // try from 00ab085c to 00bb08bb has its CatchHandler @ 00ab25e4 */
      iVar12 = *(int *)(lVar9 + 0x5c);
      fStack_f4 = param_2 - *(float *)(this + 0x4c) * 14.0;
      local_f8 = param_1 + *(float *)(this + 0x48) * -7.0 + fVar15 * *(float *)(this + 0x48) * 14.0;
      local_100 = *param_7;
      iVar3 = 0;
      if (iVar12 != 0) {
        iVar3 = (iVar2 + 1) / iVar12;
      }
      local_fc = param_7[1];
      uVar6 = ColorCombine(*(uint *)(lVar11 + lVar8 * 0x198 + 0x98),param_4,1.0);
                    /* try { // try from 00ab08c8 to 00bb08db has its CatchHandler @ 00ab27c8 */
      local_108 = 0x3f80000000000000;
                    /* try { // try from 00ab08dc to 00bb08e7 has its CatchHandler @ 00ab27cc */
                    /* try { // try from 00ab08f8 to 00bb090f has its CatchHandler @ 00ab25e4 */
      WorldCamera::RenderWithCameraAnim
                ((WorldCamera *)(fVar14 * *(float *)(*(long *)(this + 8) + 0x12e8)),uVar7,lVar9,
                 (iVar2 + 1) - iVar3 * iVar12,iVar3,&local_f8,&local_100,1,uVar6,&local_108,bVar4,0)
      ;
    }
  }
LAB_00ab0904:
  if (lVar5 == local_a8) {
                    /* try { // try from 00ab0910 to 00bb0953 has its CatchHandler @ 00ab0520 */
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}


