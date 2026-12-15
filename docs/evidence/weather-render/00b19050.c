/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* PetRenderData::Update(AvatarRenderData*, float) */

void PetRenderData::Update(AvatarRenderData *param_1,float param_2)

{
  long lVar1;
  long lVar2;
  uint uVar3;
  int iVar4;
  BaseApp *pBVar5;
  AvatarRenderData *in_x1;
  CL_Vec2 *in_x4;
  long lVar6;
  float fVar7;
  float fVar8;
  undefined8 uVar9;
  ParticleSystem *pPVar11;
  undefined4 uVar10;
  float local_90;
  float fStack_8c;
  CL_Vec2 aCStack_88 [8];
  float local_80;
  float local_7c;
  undefined4 local_78;
  undefined4 uStack_74;
  undefined4 local_70;
  undefined4 uStack_6c;
  long local_68;

  lVar2 = ___stack_chk_guard;
                    /* try { // try from 00b1906c to 00c190c7 has its CatchHandler @ 00b1906c
                       catch() { ... } // from try @ 00b1906c with catch @ 00b1906c
                       catch() { ... } // from try @ 00b19104 with catch @ 00b1906c */
  local_68 = ___stack_chk_guard;
  if (*(int *)(param_1 + 0x78) != 0) {
                    /* try { // try from 00b190c8 to 00c190cf has its CatchHandler @ 00b19130 */
    UpdateInBattle((PetRenderData *)param_1,in_x1,param_2);
    return;
  }
  uVar10 = 0x3f800000;
  if ((*(float *)(param_1 + 0x70) < 1.0) &&
     (fVar7 = *(float *)(param_1 + 0x70) + param_2, *(float *)(param_1 + 0x70) = fVar7, 1.0 <= fVar7
     )) {
                    /* try { // try from 00b190ec to 00c19103 has its CatchHandler @ 00b19184 */
    *(undefined4 *)(param_1 + 0x70) = 0x3f800000;
  }
                    /* try { // try from 00b19104 to 00c191a7 has its CatchHandler @ 00b1906c */
  if ((0.0 < *(float *)(param_1 + 0xc)) && (param_1[0x4a] != (AvatarRenderData)0x12)) {
    *(float *)(param_1 + 0xc) = *(float *)(param_1 + 0xc) - param_2;
  }
  if (0.0 < *(float *)(param_1 + 8)) {
    *(float *)(param_1 + 8) = *(float *)(param_1 + 8) - param_2;
  }
                    /* catch() { ... } // from try @ 00b190c8 with catch @ 00b19130 */
  if ((int)*(undefined8 *)(param_1 + 0x58) < 0x14) {
    local_78 = *(undefined4 *)(in_x1 + 0x1260);
    uStack_74 = *(undefined4 *)(in_x1 + 0x126c);
    CL_Vec2<float>::CL_Vec2((CL_Vec2<float> *)&local_70,(CL_Pointx *)&local_78);
    lVar6 = 0;
    do {
      lVar1 = lVar6 + 0x14;
      *(undefined4 *)(param_1 + lVar6 + 0xb8) = local_70;
      *(undefined4 *)(param_1 + lVar6 + 0xbc) = uStack_6c;
      *(undefined4 *)(param_1 + lVar6 + 0xc0) = 0;
      *(undefined4 *)(param_1 + lVar6 + 0xc4) = 0;
      *(undefined2 *)(param_1 + lVar6 + 200) = 1;
      lVar6 = lVar1;
    } while (lVar1 != 0x17c);
    *(undefined4 *)(param_1 + 0x10) = local_70;
    *(undefined4 *)(param_1 + 0x14) = uStack_6c;
    *(undefined4 *)(param_1 + 0x58) = 0x14;
                    /* catch() { ... } // from try @ 00b190ec with catch @ 00b19184 */
    fVar7 = *(float *)(param_1 + 0x5c);
  }
  else {
    fVar7 = (float)((ulong)*(undefined8 *)(param_1 + 0x58) >> 0x20);
  }
                    /* try { // try from 00b191a8 to 00c1920f has its CatchHandler @ 00b191a8
                       catch() { ... } // from try @ 00b191a8 with catch @ 00b191a8
                       catch() { ... } // from try @ 00b1922c with catch @ 00b191a8
                       catch() { ... } // from try @ 00b193a8 with catch @ 00b191a8
                       catch() { ... } // from try @ 00b19528 with catch @ 00b191a8
                       catch() { ... } // from try @ 00b195a4 with catch @ 00b191a8
                       catch() { ... } // from try @ 00b195e4 with catch @ 00b191a8
                       catch() { ... } // from try @ 00b19bf4 with catch @ 00b191a8 */
  *(float *)(param_1 + 0x60) = *(float *)(param_1 + 0x60) + param_2;
  if (fVar7 < 0.016666668) {
    fVar7 = fVar7 + param_2;
    *(float *)(param_1 + 0x5c) = fVar7;
  }
  if (fVar7 < 0.016666668) goto switchD_00b19394_default;
  *(undefined4 *)(param_1 + 0x5c) = 0;
  lVar6 = 0;
  do {
    lVar1 = lVar6 + 0x14;
    *(undefined8 *)(param_1 + lVar6 + 0xc0) = *(undefined8 *)(param_1 + lVar6 + 0xd4);
    *(undefined8 *)(param_1 + lVar6 + 0xb8) = *(undefined8 *)(param_1 + lVar6 + 0xcc);
    param_1[lVar6 + 200] = param_1[lVar6 + 0xdc];
    param_1[lVar6 + 0xc9] = param_1[lVar6 + 0xdd];
    lVar6 = lVar1;
  } while (lVar1 != 0x17c);
  lVar6 = (long)*(int *)(param_1 + 0x58) + -1;
                    /* try { // try from 00b19210 to 00c1921f has its CatchHandler @ 00b19a9c */
  if (in_x1[0x1285] == (AvatarRenderData)0x0) {
    fVar7 = *(float *)(in_x1 + 0x1254);
    fVar8 = *(float *)(in_x1 + 0x1250) + -16.0;
  }
  else {
                    /* try { // try from 00b19220 to 00c1922b has its CatchHandler @ 00b19aa4 */
    fVar8 = *(float *)(in_x1 + 0x1250) + 16.0;
    fVar7 = *(float *)(in_x1 + 0x1254) + 0.0;
                    /* try { // try from 00b1922c to 00c1927f has its CatchHandler @ 00b191a8 */
  }
  local_80 = fVar8;
  local_7c = fVar7;
  if (param_1[0x4a] == (AvatarRenderData)0x5) {
                    /* try { // try from 00b192c4 to 00c192d7 has its CatchHandler @ 00b19b64 */
    if ((*(short *)(param_1 + 0x48) == 0x1de0) && (10.0 < *(float *)(param_1 + 0x68))) {
      *(float *)(param_1 + 0x60) = param_2 + param_2 + *(float *)(param_1 + 0x60);
    }
  }
  else if (param_1[0x4a] == (AvatarRenderData)0x21) {
                    /* try { // try from 00b19280 to 00c1928b has its CatchHandler @ 00b19b00 */
    AvatarRenderData::GetHandSpot(SUB81(in_x1,0),0.0);
                    /* try { // try from 00b19290 to 00c192a3 has its CatchHandler @ 00b19b08 */
    CheckInsertPos_WallJumpClimb
              ((PetRenderData *)param_1,in_x1,(CL_Vec2 *)&local_80,aCStack_88,in_x4);
    fVar8 = local_90;
    fVar7 = fStack_8c;
  }
  *(float *)(param_1 + 0x250) = local_7c;
  *(float *)(param_1 + 0x24c) = local_80;
  *(float *)(param_1 + lVar6 * 0x14 + 0xb8) = fVar8;
  *(float *)(param_1 + lVar6 * 0x14 + 0xbc) = fVar7;
  *(undefined4 *)(param_1 + lVar6 * 0x14 + 0xc0) = *(undefined4 *)(in_x1 + 0x1258);
                    /* try { // try from 00b19304 to 00c19317 has its CatchHandler @ 00b19b68 */
  *(undefined4 *)(param_1 + lVar6 * 0x14 + 0xc4) = *(undefined4 *)(in_x1 + 0x125c);
  param_1[lVar6 * 0x14 + 0xc9] = in_x1[0x1285];
                    /* try { // try from 00b19340 to 00c1934b has its CatchHandler @ 00b19c1c */
  if ((((*(float *)(in_x1 + 0x1258) == 0.0) && (*(float *)(in_x1 + 0x125c) == 0.0)) &&
      (in_x1[0x12b4] == (AvatarRenderData)0x0)) || (in_x1[0x12b4] == (AvatarRenderData)0x9)) {
    *(float *)(param_1 + 0x68) = *(float *)(param_1 + 0x68) + param_2;
  }
  else {
    *(undefined4 *)(param_1 + 0x68) = 0;
  }
  param_1[lVar6 * 0x14 + 200] = in_x1[0x127f];
  if ((*(uint *)(param_1 + 0x48) & 0xffff) == 0) goto switchD_00b19394_default;
                    /* try { // try from 00b19378 to 00c193a7 has its CatchHandler @ 00b19c18 */
  switch(*(uint *)(param_1 + 0x48) >> 0x10 & 0xff) {
  case 1:
  case 3:
  case 9:
  case 0x17:
  case 0x19:
  case 0x1b:
    UpdateFlyer((PetRenderData *)param_1,in_x1,param_2);
                    /* try { // try from 00b193a8 to 00c193e7 has its CatchHandler @ 00b191a8 */
    break;
  case 2:
  case 0xd:
    UpdateSpinner(param_1,param_2);
    break;
  case 4:
  case 0x1e:
    UpdateKite((PetRenderData *)param_1,in_x1,param_2);
    break;
  case 5:
    goto LAB_00b19680;
  case 6:
                    /* try { // try from 00b193e8 to 00c193fb has its CatchHandler @ 00b19bfc */
    UpdateEatsYou((PetRenderData *)param_1,in_x1,param_2);
    break;
  case 10:
                    /* try { // try from 00b193fc to 00c1940f has its CatchHandler @ 00b19984 */
    UpdateFlyBeard((PetRenderData *)param_1,in_x1,param_2);
    break;
  case 0xf:
                    /* try { // try from 00b19420 to 00c19433 has its CatchHandler @ 00b19c00 */
    SetFloatWithTarget((float *)(param_1 + 0x10),*(float *)(param_1 + 0xb8),param_2 * 350.0);
                    /* try { // try from 00b19434 to 00c19463 has its CatchHandler @ 00b19a2c */
    SetFloatWithTarget((float *)(param_1 + 0x14),*(float *)(param_1 + 0xbc),param_2 * 350.0);
    *(undefined8 *)(param_1 + 0x18) = 0;
    fVar7 = (float)CL_Vec2<float>::distance
                             ((CL_Vec2<float> *)(param_1 + 0x10),(CL_Vec2 *)(param_1 + 0xb8));
    if (60.0 < fVar7) {
      *(undefined8 *)(param_1 + 0x18) = 0;
      *(undefined4 *)(param_1 + 0x10) = *(undefined4 *)(param_1 + 0xb8);
      *(undefined4 *)(param_1 + 0x14) = *(undefined4 *)(param_1 + 0xbc);
    }
    fVar7 = *(float *)(param_1 + 0x6c);
                    /* try { // try from 00b19474 to 00c19487 has its CatchHandler @ 00b19c04 */
    *(float *)(param_1 + 0x6c) = fVar7 + param_2;
                    /* try { // try from 00b19488 to 00c194b7 has its CatchHandler @ 00b19a64 */
    if (0.2 < fVar7 + param_2) {
      if (((*(long *)(in_x1 + 0x15d8) != 0) && (in_x1[0x127e] == (AvatarRenderData)0x0)) &&
         (in_x1[0x1286] == (AvatarRenderData)0x0)) {
        lVar6 = GetWorldRenderer();
                    /* try { // try from 00b194c8 to 00c194db has its CatchHandler @ 00b19c08 */
        ParticleSystem::Add((ParticleSystem *)0x0,0,0,0,0,lVar6 + 200,0x7f,
                            *(undefined4 *)(*(long *)(in_x1 + 0x15d8) + 0x30));
                    /* try { // try from 00b194dc to 00c194ef has its CatchHandler @ 00b199bc */
      }
      fVar7 = (float)RandomRangeFloat(0.1,0.2);
      *(float *)(param_1 + 0x6c) = *(float *)(param_1 + 0x6c) - fVar7;
    }
    break;
  case 0x11:
                    /* try { // try from 00b19500 to 00c19513 has its CatchHandler @ 00b19c0c */
    if (*(float *)(param_1 + 0x6c) <= 0.0) {
      SetFloatWithTarget((float *)(param_1 + 0x10),*(float *)(param_1 + 0xb8),param_2 * 350.0);
      SetFloatWithTarget((float *)(param_1 + 0x14),*(float *)(param_1 + 0xbc),param_2 * 350.0);
      *(undefined8 *)(param_1 + 0x18) = 0;
      fVar7 = (float)CL_Vec2<float>::distance
                               ((CL_Vec2<float> *)(param_1 + 0x10),(CL_Vec2 *)(param_1 + 0xb8));
      if (250.0 < fVar7) {
        *(undefined8 *)(param_1 + 0x18) = 0;
        *(undefined4 *)(param_1 + 0x10) = *(undefined4 *)(param_1 + 0xb8);
        *(undefined4 *)(param_1 + 0x14) = *(undefined4 *)(param_1 + 0xbc);
      }
    }
    else {
      *(float *)(param_1 + 0x6c) = *(float *)(param_1 + 0x6c) - param_2;
                    /* try { // try from 00b19514 to 00c19527 has its CatchHandler @ 00b199f4 */
      UpdateFlyer((PetRenderData *)param_1,in_x1,param_2);
    }
    if ((*(long *)(in_x1 + 0x15d8) != 0) && (*(char *)(*(long *)(in_x1 + 0x15d8) + 0x128) == '\0'))
    {
      *(undefined4 *)(param_1 + 0x6c) = 0x40000000;
    }
    if ((in_x1[0x12b4] == (AvatarRenderData)0x6) &&
       (((int)(*(float *)(param_1 + 0x60) / 0.1) & 1U) != 0)) {
      lVar6 = GetWorldRenderer();
                    /* WARNING: Load size is inaccurate */
      pPVar11._0_4_ = *(ParticleSystem **)(param_1 + 0x10);
      uVar10 = *(undefined4 *)(param_1 + 0x14);
      uVar9 = RandomRangeFloat(0.0,360.0);
      ParticleSystem::Add(pPVar11._0_4_,uVar10,uVar9,0x41a00000,0,lVar6 + 200,0x2b,0);
    }
    break;
  case 0x12:
                    /* try { // try from 00b19528 to 00c1958f has its CatchHandler @ 00b191a8 */
    UpdateSoccer((PetRenderData *)param_1,in_x1,param_2);
    break;
  case 0x1c:
  case 0x1d:
    UpdateHop(param_1,param_2);
    break;
  case 0x20:
    UpdateHoverBehind((PetRenderData *)param_1,in_x1,param_2,180.0);
  case 0xb:
  case 0x1f:
    UpdateHoverBehind((PetRenderData *)param_1,in_x1,param_2,90.0);
    break;
  case 0x21:
                    /* try { // try from 00b19590 to 00c195a3 has its CatchHandler @ 00b19914 */
    if (((param_1[0x248] != (AvatarRenderData)0x0) && (7.0 < *(float *)(param_1 + 0x68))) &&
       ((in_x1[0x127e] == (AvatarRenderData)0x0 && (in_x1[0x1286] == (AvatarRenderData)0x0)))) {
      pBVar5 = (BaseApp *)GetBaseApp();
      BaseApp::GetActiveTimingSystem(pBVar5);
                    /* try { // try from 00b195a4 to 00c195bf has its CatchHandler @ 00b191a8 */
      uVar3 = GetTick();
      if (*(float *)(param_1 + 0x6c) < (float)uVar3) {
        pBVar5 = (BaseApp *)GetBaseApp();
        BaseApp::GetActiveTimingSystem(pBVar5);
                    /* try { // try from 00b195c0 to 00c195e3 has its CatchHandler @ 00b19914 */
        iVar4 = GetTick();
        *(float *)(param_1 + 0x6c) = (float)(iVar4 + 2000);
        lVar6 = GetWorldRenderer();
                    /* WARNING: Load size is inaccurate */
                    /* try { // try from 00b195e4 to 00c19b8b has its CatchHandler @ 00b191a8 */
        if (param_1[0x38] == (AvatarRenderData)0x0) {
          uVar10 = 0;
        }
        ParticleSystem::Add(*(ParticleSystem **)(param_1 + 0x10),*(float *)(param_1 + 0x14) + -16.0,
                            uVar10,0,0,lVar6 + 200,5,0);
      }
    }
  case 0:
  case 7:
  case 8:
  case 0xc:
  case 0xe:
  case 0x10:
  case 0x13:
  case 0x14:
  case 0x15:
  case 0x16:
  case 0x18:
  case 0x1a:
    SetFloatWithTarget((float *)(param_1 + 0x10),*(float *)(param_1 + 0xb8),param_2 * 350.0);
    SetFloatWithTarget((float *)(param_1 + 0x14),*(float *)(param_1 + 0xbc),param_2 * 350.0);
    *(undefined8 *)(param_1 + 0x18) = 0;
    fVar7 = (float)CL_Vec2<float>::distance
                             ((CL_Vec2<float> *)(param_1 + 0x10),(CL_Vec2 *)(param_1 + 0xb8));
    if (60.0 < fVar7) {
      *(undefined8 *)(param_1 + 0x18) = 0;
      *(undefined4 *)(param_1 + 0x10) = *(undefined4 *)(param_1 + 0xb8);
      *(undefined4 *)(param_1 + 0x14) = *(undefined4 *)(param_1 + 0xbc);
    }
    break;
  case 0x22:
    UpdateRemoteDrone((PetRenderData *)param_1,in_x1,param_2);
    break;
  case 0x23:
LAB_00b19680:
    UpdateFlySleep(param_1,param_2,SUB81(in_x1,0));
  }
switchD_00b19394_default:
  if (lVar2 != local_68) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
  return;
}
