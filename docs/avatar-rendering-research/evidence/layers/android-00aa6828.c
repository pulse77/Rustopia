
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* AvatarRenderer::RenderFace(float, float, int, int, bool, int) */

void __thiscall
AvatarRenderer::RenderFace
          (AvatarRenderer *this,float param_1,float param_2,int param_3,int param_4,bool param_5,
          int param_6)

{
  uint uVar1;
  AvatarRenderData *this_00;
  long lVar2;
  undefined8 uVar3;
  int iVar4;
  AvatarRenderer *pAVar5;
  uint uVar6;
  long lVar7;
  int iVar8;
  uint uVar9;
  ulong uVar10;
  undefined8 uVar11;
  float fVar12;
  float fVar13;
  float fVar14;
  undefined8 local_108;
  float local_100;
  float fStack_fc;
  float local_f8;
  float fStack_f4;
  undefined8 local_f0;
  float local_e8;
  float fStack_e4;
  float local_e0;
  float fStack_dc;
  undefined8 local_d8;
  float local_d0;
  float fStack_cc;
  float local_c8;
  float fStack_c4;
  undefined8 local_c0;
  float local_b8;
  float fStack_b4;
  float local_b0;
  float fStack_ac;
  long local_a8;
  
  lVar7 = ___stack_chk_guard;
                    /* try { // try from 00aa6834 to 00ba6847 has its CatchHandler @ 00aa782c */
                    /* try { // try from 00aa6848 to 00ba686b has its CatchHandler @ 00aa7338 */
                    /* try { // try from 00aa686c to 00ba687f has its CatchHandler @ 00aa7830 */
  local_a8 = ___stack_chk_guard;
  this_00 = *(AvatarRenderData **)(this + 8);
  iVar4 = *(int *)(this_00 + 0x1378);
  uVar9 = (uint)(byte)this_00[0x12f0];
  if (iVar4 == 0) {
    iVar4 = 0;
LAB_00aa6910:
                    /* try { // try from 00aa6910 to 00ba694f has its CatchHandler @ 00aa62b4 */
    if ((iVar4 == 0) && (this_00[0x12b4] != (AvatarRenderData)0x9)) {
      lVar2 = AvatarRenderData::GetClothingItems(this_00);
      if ((*(short *)(lVar2 + 8) == 0x492) &&
         ((*(AvatarRenderData **)(this + 8))[0x12f0] != (AvatarRenderData)0x5)) {
        uVar9 = 0x17;
      }
      lVar2 = AvatarRenderData::GetClothingItems(*(AvatarRenderData **)(this + 8));
                    /* try { // try from 00aa6950 to 00ba6963 has its CatchHandler @ 00aa799c */
                    /* try { // try from 00aa6964 to 00ba6973 has its CatchHandler @ 00aa79a0 */
      if ((*(short *)(lVar2 + 8) == 0x538) &&
         ((*(AvatarRenderData **)(this + 8))[0x12f0] != (AvatarRenderData)0x5)) {
        uVar9 = 0x18;
      }
                    /* try { // try from 00aa6974 to 00ba6987 has its CatchHandler @ 00aa79a8 */
      lVar2 = AvatarRenderData::GetClothingItems(*(AvatarRenderData **)(this + 8));
      this_00 = *(AvatarRenderData **)(this + 8);
                    /* try { // try from 00aa6988 to 00ba6993 has its CatchHandler @ 00aa79b0 */
      if ((*(short *)(lVar2 + 8) == 0xa8a) && (this_00[0x12f0] != (AvatarRenderData)0x5)) {
        uVar9 = 7;
      }
    }
  }
  else if (this_00[0x12b4] != (AvatarRenderData)0x9) {
    uVar6 = uVar9;
                    /* try { // try from 00aa68a8 to 00ba68b3 has its CatchHandler @ 00aa7a7c */
    if (iVar4 == 6) {
      uVar1 = GetTick(0);
      this_00 = *(AvatarRenderData **)(this + 8);
      uVar6 = (uint)(byte)this_00[0x12f0];
                    /* try { // try from 00aa68e0 to 00ba690f has its CatchHandler @ 00aa79f8 */
      iVar4 = 6;
      if (uVar1 % 300 < 100) {
        iVar4 = 7;
      }
    }
    if ((uVar6 != 3) && (uVar6 != 5)) {
      uVar9 = iVar4 + 7;
    }
    goto LAB_00aa6910;
  }
  if ((this_00[0x12b4] == (AvatarRenderData)0x14) ||
     (fVar14 = *(float *)(this_00 + 0x1368), 0.0 < fVar14)) {
    fVar14 = (float)RandomRangeFloat(-1.0,1.0);
    param_1 = fVar14 + param_1;
                    /* try { // try from 00aa69d8 to 00ba69eb has its CatchHandler @ 00aa7a00 */
    fVar14 = (float)RandomRangeFloat(-1.0,1.0);
    this_00 = *(AvatarRenderData **)(this + 8);
    param_2 = fVar14 + param_2;
    fVar14 = *(float *)(this_00 + 0x1368);
  }
  uVar1 = *(uint *)(this_00 + 0x1244);
                    /* try { // try from 00aa69ec to 00ba69fb has its CatchHandler @ 00aa7a08 */
  uVar6 = 0xb;
  if ((uVar1 & 0x20000) == 0) {
    uVar6 = uVar9;
  }
                    /* try { // try from 00aa69fc to 00ba6a0f has its CatchHandler @ 00aa7a10 */
  uVar9 = 5;
  if ((uVar1 & 0x10000) == 0) {
    uVar9 = uVar6;
  }
  uVar6 = 0xb;
  if (fVar14 <= 0.0) {
    uVar6 = uVar9;
  }
  if ((uVar1 >> 4 & 1) == 0) {
                    /* try { // try from 00aa6a10 to 00ba6a1b has its CatchHandler @ 00aa7a18 */
    uVar9 = AvatarRenderData::GetRenderObjectFlags(this_00);
    this_00 = *(AvatarRenderData **)(this + 8);
    uVar1 = *(uint *)(this_00 + 0x1244);
    if ((uVar9 & 8) != 0 || (uVar1 & 0x1000) != 0) goto LAB_00aa6a30;
    if (param_6 != 0) goto LAB_00aa6d14;
  }
  else {
LAB_00aa6a30:
    if ((param_6 != 0) || ((uVar1 & 4) == 0)) goto LAB_00aa6d14;
  }
                    /* try { // try from 00aa6a50 to 00ba6a77 has its CatchHandler @ 00aa7428 */
  uVar9 = uVar6 + 8;
                    /* try { // try from 00aa6a78 to 00ba6a8b has its CatchHandler @ 00aa78c8 */
  uVar1 = uVar6 + 7;
  if (-1 < (int)uVar6) {
    uVar1 = uVar6;
  }
  iVar4 = (int)uVar1 >> 3;
  if (-1 < (int)(uVar6 + 1)) {
    uVar9 = uVar6 + 1;
  }
  iVar8 = 2;
  while( true ) {
    uVar10 = (ulong)(uint)param_4;
    pAVar5 = this + 0x78;
    if ((iVar8 + -1 != 0) &&
       (uVar10 = *(ulong *)(this_00 + 0x1238), pAVar5 = this + 0x68, iVar8 == 0)) {
      uVar10 = uVar10 >> 0x20;
      pAVar5 = this + 0x70;
    }
    uVar11 = *(undefined8 *)pAVar5;
    uVar3 = GetCamera();
                    /* try { // try from 00aa6aec to 00ba6b1b has its CatchHandler @ 00aa79fc */
    local_b8 = *(float *)(this + 0x48);
    fStack_b4 = *(float *)(this + 0x4c);
    local_b0 = param_1 + local_b8 * *(float *)(*(long *)(this + 8) + 0x12cc);
    fStack_ac = param_2 + fStack_b4 * *(float *)(*(long *)(this + 8) + 0x12d0);
                    /* try { // try from 00aa6b2c to 00ba6b3f has its CatchHandler @ 00aa795c */
                    /* try { // try from 00aa6b40 to 00ba6b6f has its CatchHandler @ 00aa75e8 */
    local_c0 = 0;
    WorldCamera::RenderWithCameraAnim
              ((WorldCamera *)0x0,uVar3,uVar11,(int)uVar6 % 8,iVar4,&local_b0,&local_b8,2,
               uVar10 & 0xffffffff,&local_c0,param_5,0);
    if (uVar6 == 0x1e) {
                    /* try { // try from 00aa6b70 to 00ba6bb7 has its CatchHandler @ 00aa62b4 */
      fVar14 = ((360.0 - *(float *)(*(long *)(this + 8) + 0x12bc) * 180.0) * 3.1415927) / 180.0;
      fVar12 = cosf(fVar14);
      fVar13 = sinf(fVar14);
      fVar14 = -(fVar12 + fVar12);
      if (!param_5) {
        fVar14 = fVar12 + fVar12;
      }
      uVar3 = GetCamera();
      local_d0 = *(float *)(this + 0x48);
      fStack_cc = *(float *)(this + 0x4c);
                    /* try { // try from 00aa6bb8 to 00ba6bcb has its CatchHandler @ 00aa7960 */
                    /* try { // try from 00aa6bcc to 00ba6bdb has its CatchHandler @ 00aa7964 */
      local_c8 = fVar14 * local_d0 + param_1 + local_d0 * *(float *)(*(long *)(this + 8) + 0x12cc);
      fStack_c4 = (fVar13 + fVar13) * fStack_cc +
                  param_2 + fStack_cc * *(float *)(*(long *)(this + 8) + 0x12d0);
                    /* try { // try from 00aa6bdc to 00ba7853 has its CatchHandler @ 00aa62b4 */
      local_d8 = 0;
      WorldCamera::RenderWithCameraAnim
                ((WorldCamera *)0x0,uVar3,uVar11,(uVar6 + 1) - (uVar9 & 0xfffffff8),iVar4,&local_c8,
                 &local_d0,2,uVar10 & 0xffffffff,&local_d8,param_5,0);
    }
    if (iVar8 == 0) break;
                    /* try { // try from 00aa6ab4 to 00ba6abf has its CatchHandler @ 00aa7a80 */
    this_00 = *(AvatarRenderData **)(this + 8);
    iVar8 = iVar8 + -1;
  }
  uVar3 = GetCamera();
  local_e8 = *(float *)(this + 0x48);
  fStack_e4 = *(float *)(this + 0x4c);
  local_e0 = param_1 + local_e8 * *(float *)(*(long *)(this + 8) + 0x12cc);
  fStack_dc = param_2 + fStack_e4 * *(float *)(*(long *)(this + 8) + 0x12d0);
  local_f0 = 0;
  WorldCamera::RenderWithCameraAnim
            ((WorldCamera *)0x0,uVar3,*(undefined8 *)(this + 0x78),(int)uVar6 % 8,iVar4 + 4,
             &local_e0,&local_e8,2,param_3,&local_f0,param_5,0);
  lVar7 = ___stack_chk_guard;
  if ((uVar6 == 0) && (1.0 <= *(float *)(*(long *)(this + 8) + 0x1344))) {
    uVar3 = GetCamera();
    local_100 = *(float *)(this + 0x48);
    fStack_fc = *(float *)(this + 0x4c);
    local_f8 = param_1 + local_100 * *(float *)(*(long *)(this + 8) + 0x12cc);
    fStack_f4 = param_2 + fStack_fc * *(float *)(*(long *)(this + 8) + 0x12d0);
    local_108 = 0;
    WorldCamera::RenderWithCameraAnim
              ((WorldCamera *)0x0,uVar3,*(undefined8 *)(this + 0x78),5,3,&local_f8,&local_100,2,
               param_3,&local_108,param_5,0);
  }
LAB_00aa6d14:
  if (lVar7 == local_a8) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}


