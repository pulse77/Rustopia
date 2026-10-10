
void FUN_1400d9d1c(longlong param_1,longlong param_2,float *param_3)

{
  float fVar1;
  float fVar2;
  float fVar3;
  float fVar4;
  byte bVar5;
  undefined1 uVar6;
  undefined8 *puVar7;
  longlong *plVar8;
  char cVar9;
  longlong lVar10;
  undefined8 uVar11;
  float *pfVar12;
  longlong lVar13;
  undefined8 uVar14;
  undefined8 *puVar15;
  undefined4 uVar16;
  float fVar17;
  undefined4 uVar18;
  undefined4 uVar19;
  float fVar20;
  float fVar21;
  undefined1 local_res8 [8];
  float *in_stack_fffffffffffffed8;
  uint in_stack_fffffffffffffee8;
  float local_e8;
  float local_e4;
  float local_d8;
  float local_d4;
  float local_c8;
  float local_c4;
  
  lVar10 = FUN_1400a2050();
  DAT_14040a8b0 = DAT_14040a8b0 + 8.0;
  fVar21 = ((float)(*(uint *)(lVar10 + 0x2ec) % 2000) * 360.0) / 2000.0;
  if ((((*(uint *)(param_2 + 0x230) >> 0x17 & 1) != 0) ||
      (cVar9 = FUN_140246e3c(param_2,8), cVar9 != '\0')) && (180.0 < fVar21)) {
    in_stack_fffffffffffffed8 = &local_c8;
    FUN_1400ef3d8(param_1,fVar21,*(float *)(param_2 + 0x10) * 0.5 + *(float *)(param_2 + 8),
                  *(float *)(param_2 + 0x14) * 0.5 + *(float *)(param_2 + 0xc),
                  in_stack_fffffffffffffed8,param_2);
  }
  if (((byte)((uint)*(undefined4 *)(param_2 + 0x230) >> 0x19) & 1) != 0) {
    if (180.0 < fVar21) {
      in_stack_fffffffffffffed8 = &local_c8;
      FUN_1400ef3d8(param_1,fVar21,*(float *)(param_2 + 0x10) * 0.5 + *(float *)(param_2 + 8),
                    *(float *)(param_2 + 0x14) * 0.5 + *(float *)(param_2 + 0xc),
                    in_stack_fffffffffffffed8,param_2);
    }
    lVar10 = FUN_1401b4b9c();
    lVar10 = FUN_14019c89c(lVar10 + 200);
    if (lVar10 != 0) {
      *(undefined4 *)(lVar10 + 0x3c) = 1;
      fVar20 = param_3[1];
      fVar1 = *(float *)(param_2 + 0x14);
      fVar2 = *(float *)(param_2 + 0x10);
      fVar3 = *(float *)(param_2 + 0xc);
      fVar4 = *(float *)(param_2 + 8);
      fVar17 = (float)FUN_14008c478();
      local_d8 = (float)FUN_14008c478();
      local_e8 = 0.0;
      local_e4 = 0.0;
      local_d4 = fVar17;
      local_c8 = floorf(fVar2 * 0.5 + fVar4);
      local_c4 = floorf((fVar1 * 0.5 + fVar3) - fVar20 * 9.0);
      uVar11 = FUN_1401b4b80();
      in_stack_fffffffffffffee8 = 0;
      in_stack_fffffffffffffed8 = &local_c8;
      FUN_1402a70d8(uVar11,lVar10,7,7,in_stack_fffffffffffffed8,&local_d8,1,0xffffff80,0,&local_e8,0
                    ,0);
      *(undefined4 *)(lVar10 + 0x3c) = 2;
    }
  }
  uVar16 = (undefined4)((ulonglong)in_stack_fffffffffffffed8 >> 0x20);
  if ((*(uint *)(param_2 + 0x15ec) & 0x80000) != 0) {
    local_c8 = *param_3;
    local_c4 = param_3[1];
    uVar18 = FUN_14008c478();
    uVar19 = FUN_14008c478();
    in_stack_fffffffffffffee8 = in_stack_fffffffffffffee8 & 0xffffff00;
    in_stack_fffffffffffffed8 = (float *)CONCAT44(uVar16,0xa0ff8080);
    FUN_1400da838(param_1,param_2 + 0x3c8,uVar19,uVar18,in_stack_fffffffffffffed8,&local_c8,
                  in_stack_fffffffffffffee8);
  }
  lVar10 = FUN_140246ce0(param_2);
  uVar16 = (undefined4)((ulonglong)in_stack_fffffffffffffed8 >> 0x20);
  if (*(short *)(lVar10 + 2) == 0x2128) {
    local_c8 = *param_3;
    local_c4 = param_3[1];
    uVar18 = FUN_14008c478(0x2128,0x40400000);
    uVar19 = FUN_14008c478();
    in_stack_fffffffffffffed8 = (float *)CONCAT44(uVar16,0x283cdc80);
    FUN_1400da838(param_1,param_2 + 0x3c8,uVar19,uVar18,in_stack_fffffffffffffed8,&local_c8,
                  in_stack_fffffffffffffee8 & 0xffffff00);
  }
  local_c8 = *param_3;
  local_c4 = param_3[1];
  in_stack_fffffffffffffed8 = (float *)((ulonglong)in_stack_fffffffffffffed8 & 0xffffffff00000000);
  FUN_1400da838(param_1,param_2 + 0x3c8,0,0,in_stack_fffffffffffffed8,&local_c8,1);
  lVar10 = *(longlong *)(param_1 + 8);
  if (((*(char *)(lVar10 + 0x1294) == '\x04') && (*(int *)(lVar10 + 0x1284) == 7)) &&
     (((*(byte *)(lVar10 + 0x1226) & 1) == 0 &&
      (lVar10 = FUN_140246ce0(param_2), *(short *)(lVar10 + 8) != 0x10c0)))) {
    DAT_14040a8b0 = DAT_14040a8b0 + 173620.0;
    bVar5 = *(byte *)(*(longlong *)(param_1 + 8) + 0x1398);
    pfVar12 = (float *)FUN_140259374(*(longlong *)(param_1 + 8) + 0x1360,local_res8);
    fVar20 = *pfVar12;
    lVar10 = FUN_140259374(*(longlong *)(param_1 + 8) + 0x1360,local_res8);
    fVar1 = *(float *)(lVar10 + 4);
    if ((*(char *)(*(longlong *)(param_1 + 8) + 0x125e) == '\0') &&
       ((*(uint *)(*(longlong *)(param_1 + 8) + 0x1224) >> 2 & 1) == 0)) {
      if (DAT_14040a8b0 < 19.1831) {
        DAT_14040a8ac = DAT_14040a8ac - DAT_14040a8a8;
      }
      lVar13 = FUN_140246ce0(param_2);
      lVar10 = *(longlong *)(param_1 + 8);
      uVar6 = *(undefined1 *)(lVar10 + 0x1398);
      uVar16 = 0xd5bbbfff;
      if (*(short *)(lVar13 + 10) != 0x10ec) {
        uVar16 = 0xc0d16aff;
      }
      local_c8 = 0.0;
      local_c4 = 0.0;
      local_d8 = *(float *)(lVar10 + 0x12a0);
      local_d4 = *(float *)(lVar10 + 0x12a4);
      local_e8 = (fVar20 + 2.0) - (float)((uint)bVar5 << 2);
      local_e4 = fVar1 + 9.0;
      uVar11 = FUN_1401b4b80();
      in_stack_fffffffffffffed8 = &local_e8;
      FUN_1402a70d8(uVar11,*(undefined8 *)(param_1 + 0x88),9,0,in_stack_fffffffffffffed8,&local_d8,5
                    ,uVar16,*(undefined4 *)(lVar10 + 0x12cc),&local_c8,uVar6,0);
    }
  }
  if ((((*(uint *)(param_2 + 0x230) >> 0x17 & 1) != 0) ||
      (cVar9 = FUN_140246e3c(param_2,8), cVar9 != '\0')) && (fVar21 <= 180.0)) {
    in_stack_fffffffffffffed8 = &local_c8;
    FUN_1400ef3d8(param_1,fVar21,*(float *)(param_2 + 0x10) * 0.5 + *(float *)(param_2 + 8),
                  *(float *)(param_2 + 0x14) * 0.5 + *(float *)(param_2 + 0xc),
                  in_stack_fffffffffffffed8,param_2);
  }
  if ((((byte)((uint)*(undefined4 *)(param_2 + 0x230) >> 0x19) & 1) != 0) && (fVar21 <= 180.0)) {
    in_stack_fffffffffffffed8 = &local_c8;
    FUN_1400ef3d8(param_1,fVar21,*(float *)(param_2 + 0x10) * 0.5 + *(float *)(param_2 + 8),
                  *(float *)(param_2 + 0x14) * 0.5 + *(float *)(param_2 + 0xc),
                  in_stack_fffffffffffffed8,param_2);
  }
  lVar10 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8));
  if (*(short *)(lVar10 + 10) == 0xb9a) {
    fVar21 = (float)FUN_14009045c(1000);
    fVar20 = (float)FUN_14009045c(0x359);
    local_c8 = 0.0;
    local_c4 = 0.0;
    local_d4 = fVar20 * 0.1 + 1.5;
    local_e8 = *(float *)(param_2 + 0x10) * 0.5 + *(float *)(param_2 + 8);
    local_e4 = *(float *)(param_2 + 0x14) * 0.5 + *(float *)(param_2 + 0xc);
    local_d8 = fVar21 * 0.1 + 1.5;
    lVar10 = FUN_1401b4b9c();
    uVar11 = FUN_14019c89c(lVar10 + 200);
    uVar14 = FUN_1401b4b80();
    in_stack_fffffffffffffed8 = &local_e8;
    FUN_1402a70d8(uVar14,uVar11,2,8,in_stack_fffffffffffffed8,&local_d8,1,0xffffff78,0,&local_c8,0,0
                 );
    DAT_14040a8ac = DAT_14040a8ac + 1;
  }
  lVar10 = *(longlong *)(param_1 + 8);
  if (((*(char *)(lVar10 + 0x125d) == '\0') && (*(char *)(lVar10 + 0x125e) == '\0')) &&
     (0x7fffffff < *(uint *)(param_2 + 0x1bdc))) {
    puVar7 = *(undefined8 **)(lVar10 + 0x1608);
    for (puVar15 = *(undefined8 **)(lVar10 + 0x1600); puVar15 != puVar7; puVar15 = puVar15 + 1) {
      plVar8 = (longlong *)*puVar15;
      DAT_14040a8b0 = DAT_14040a8b0 + 72390.6;
      cVar9 = (**(code **)(*plVar8 + 0x140))(plVar8);
      if (cVar9 != '\0') {
        DAT_14040a8ac = DAT_14040a8ac + 0x19;
        (**(code **)(*plVar8 + 0x58))(plVar8);
        return;
      }
    }
    lVar10 = *(longlong *)(param_1 + 8);
    FUN_1400d6aa0(param_1 + 0x10,lVar10 + 0x1360,lVar10,lVar10 + 0x1370,
                  (ulonglong)in_stack_fffffffffffffed8 & 0xffffffffffffff00,0x3f800000);
  }
  return;
}


