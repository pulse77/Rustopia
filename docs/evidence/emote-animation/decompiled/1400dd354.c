void FUN_1400dd354(longlong param_1,float param_2,float param_3,undefined4 param_4,int param_5)
{
  byte bVar1;
  undefined2 uVar2;
  ushort uVar3;
  char cVar4;
  int iVar5;
  undefined2 *puVar6;
  longlong lVar7;
  undefined8 uVar8;
  undefined8 uVar9;
  char cVar10;
  uint uVar11;
  float fVar12;
  float fVar13;
  float fVar14;
  float fVar15;
  undefined8 local_res8;
  float *in_stack_fffffffffffffed8;
  ulonglong in_stack_fffffffffffffee8;
  undefined4 uVar16;
  uint uVar17;
  float local_e8;
  float local_e4;
  undefined4 local_d8;
  float local_d4;
  float local_c8;
  float local_c4;
  FUN_1400da540(param_1,param_4);
  cVar4 = FUN_1400d5f0c(*(undefined8 *)(param_1 + 8),1);
  uVar11 = 0;
  if ((cVar4 != '\0') || (*(char *)(*(longlong *)(param_1 + 8) + 0x1294) == '\t')) {
    param_3 = param_3 - *(float *)(*(longlong *)(param_1 + 8) + 0x12b4);
  }
  puVar6 = (undefined2 *)FUN_1400ad08c();
  lVar7 = *(longlong *)(param_1 + 8);
  fVar12 = *(float *)(lVar7 + 0x1248);
  fVar13 = *(float *)(lVar7 + 0x1240);
  bVar1 = *(byte *)(lVar7 + 0x1265);
  fVar15 = (float)(int)((fVar12 + fVar13) * 0.5 * 0.03125) * 32.0;
  fVar14 = (float)(int)((*(float *)(lVar7 + 0x124c) + *(float *)(lVar7 + 0x1244)) * 0.5 * 0.03125) *
           32.0 + (*(float *)(lVar7 + 0x124c) - *(float *)(lVar7 + 0x1244)) * 0.5;
  if ((((fVar15 < 0.0) || (fVar14 < 0.0)) ||
      (lVar7 = FUN_1401b4bb8(), (float)*(int *)(lVar7 + 8) * 32.0 <= fVar15)) ||
     (lVar7 = FUN_1401b4bb8(), (float)*(int *)(lVar7 + 0xc) * 32.0 <= fVar14)) {
    fVar15 = *(float *)(*(longlong *)(param_1 + 8) + 0x1230);
    fVar14 = *(float *)(*(longlong *)(param_1 + 8) + 0x1234);
  }
  fVar13 = ((float)((uint)bVar1 << 3) + param_2 + 2.0) * *(float *)(param_1 + 0x48) +
           (fVar12 - fVar13) * 0.5 + fVar15;
  fVar12 = ((param_3 - 3.0) + 16.0) * *(float *)(param_1 + 0x4c) + fVar14;
  iVar5 = FUN_1402d3d58();
  if (iVar5 % 100 == 3) {
    DAT_14040a8b0 = DAT_14040a8b0 + (float)(int)DAT_14040a8a8;
  }
  if (param_5 == 0x4e8) {
    fVar12 = fVar12 + 2.0;
  }
  if (param_5 == 0x1810) {
    fVar12 = fVar12 + 2.0;
  }
  if (param_5 == 0x191a) {
    fVar12 = fVar12 + 2.0;
  }
  if (((*(char *)(*(longlong *)(param_1 + 8) + 0x125e) == '\0') &&
      (uVar17 = *(uint *)(*(longlong *)(param_1 + 8) + 0x1224), (uVar17 >> 5 & 1) == 0)) &&
     ((uVar17 >> 2 & 1) == 0)) {
    local_res8 = 0;
    DAT_14040a8ac = DAT_14040a8ac - ((int)DAT_14040a8a8 + (int)DAT_14040a8b0);
    uVar9 = *(undefined8 *)(param_1 + 8);
    uVar8 = FUN_1400eff7c(param_1,*(undefined8 *)(param_1 + 0x58),&local_res8,1,
                          (ulonglong)in_stack_fffffffffffffed8 & 0xffffffffffffff00,puVar6,uVar9);
    uVar16 = (undefined4)((ulonglong)uVar9 >> 0x20);
    DAT_14040a8ac = DAT_14040a8ac + 0x51;
    local_d4 = *(float *)(param_1 + 0x4c);
    local_d8 = *(undefined4 *)(param_1 + 0x48);
    local_e8 = 0.0;
    local_e4 = 0.0;
    local_c4 = fVar12 - local_d4 * 16.0;
    local_c8 = fVar13;
    uVar9 = FUN_1401b4b80();
    in_stack_fffffffffffffee8 = CONCAT44(uVar16,2);
    in_stack_fffffffffffffed8 = &local_c8;
    FUN_1402a70d8(uVar9,uVar8,local_res8 & 0xffffffff,local_res8._4_4_,in_stack_fffffffffffffed8,
                  &local_d8,in_stack_fffffffffffffee8,*(undefined4 *)(param_1 + 0x28),0,&local_e8,
                  bVar1,0);
    if (DAT_14040a8b0 < 142.845) {
      DAT_14040a8ac = DAT_14040a8ac - DAT_14040a8a8;
    }
  }
  uVar16 = (undefined4)((ulonglong)in_stack_fffffffffffffed8 >> 0x20);
  uVar2 = puVar6[4];
  uVar9 = FUN_1400a20d8();
  lVar7 = FUN_1402788a8(uVar9,uVar2);
  if (*(int *)(lVar7 + 0x58) == 0xd) {
    uVar9 = CONCAT44(uVar16,*(undefined4 *)(param_1 + 0x2c));
    FUN_1400eaff4(param_1,fVar13,fVar12,puVar6[4],uVar9,bVar1);
    uVar16 = (undefined4)((ulonglong)uVar9 >> 0x20);
  }
  uVar17 = (uint)(in_stack_fffffffffffffee8 >> 0x20);
  if ((*(byte *)(*(longlong *)(param_1 + 8) + 0x1226) & 1) == 0) {
    in_stack_fffffffffffffee8 = CONCAT44(uVar17,param_4);
  }
  else {
    DAT_14040a8ac = DAT_14040a8ac + 0x1b;
    if (*(int *)(param_1 + 0x34) != 0) goto LAB_1400dd75a;
    in_stack_fffffffffffffee8 = (ulonglong)uVar17 << 0x20;
  }
  uVar9 = CONCAT44(uVar16,*(undefined4 *)(param_1 + 0x2c));
  FUN_1400e6794(param_1,fVar13,fVar12,*(undefined4 *)(param_1 + 0x28),uVar9,bVar1,
                in_stack_fffffffffffffee8);
  uVar16 = (undefined4)((ulonglong)uVar9 >> 0x20);
LAB_1400dd75a:
  uVar3 = puVar6[7];
  lVar7 = FUN_1400a20d8();
  uVar2 = puVar6[7];
  iVar5 = *(int *)((ulonglong)uVar3 * 0x378 + 0x58 + *(longlong *)(lVar7 + 8));
  uVar9 = FUN_1400a20d8();
  lVar7 = FUN_140278860(uVar9,uVar2);
  uVar2 = puVar6[4];
  if (((byte)((ushort)*(undefined2 *)(lVar7 + 0x72) >> 0xd) & 1) == 0) {
    uVar11 = (uint)(iVar5 - 0xfU < 3);
  }
  uVar9 = FUN_1400a20d8();
  lVar7 = FUN_140278860(uVar9,uVar2);
  uVar2 = puVar6[4];
  if (((byte)((ushort)*(undefined2 *)(lVar7 + 0x72) >> 0xd) & 1) != 0) {
    uVar11 = 2;
  }
  uVar9 = FUN_1400a20d8();
  lVar7 = FUN_1402788a8(uVar9,uVar2);
  if (*(int *)(lVar7 + 0x58) == 0xd) {
    uVar11 = 0xffffffff;
  }
  if (uVar11 == 0) {
    uVar9 = CONCAT44(uVar16,*(undefined4 *)(param_1 + 0x2c));
    FUN_1400eaff4(param_1,fVar13,fVar12,puVar6[4],uVar9,bVar1);
    uVar16 = (undefined4)((ulonglong)uVar9 >> 0x20);
  }
  uVar9 = CONCAT44(uVar16,*(undefined4 *)(param_1 + 0x2c));
  FUN_1400eb55c(param_1,fVar13,fVar12,puVar6[7],uVar9,bVar1);
  uVar16 = (undefined4)((ulonglong)uVar9 >> 0x20);
  if (uVar11 == 1) {
    uVar9 = CONCAT44(uVar16,*(undefined4 *)(param_1 + 0x2c));
    FUN_1400eaff4(param_1,fVar13,fVar12,puVar6[4],uVar9,bVar1);
    uVar16 = (undefined4)((ulonglong)uVar9 >> 0x20);
  }
  FUN_1400ebc04(param_1,fVar13,fVar12,*puVar6,CONCAT44(uVar16,*(undefined4 *)(param_1 + 0x2c)),bVar1
               );
  if (uVar11 == 2) {
    FUN_1400eaff4(param_1,fVar13,fVar12,puVar6[4],*(undefined4 *)(param_1 + 0x2c),bVar1);
  }
  FUN_1400ec338(param_1,fVar13,fVar12,*(undefined4 *)(param_1 + 0x2c),bVar1);
  cVar4 = (param_5 == 0x4e8) + '\x01';
  if (param_5 == 0x1810) {
    cVar4 = '\x03';
  }
  if (*(char *)(*(longlong *)(param_1 + 8) + 0x125e) == '\0') {
    local_c8 = 0.0;
    local_c4 = 0.0;
    local_e4 = fVar14 + -5.0;
    local_d8 = 0x3f800000;
    local_d4 = 1.0;
    cVar10 = '\0';
    if (param_5 != 0x191a) {
      cVar10 = cVar4;
    }
    local_e8 = fVar15;
    uVar9 = FUN_1401b4b80();
    FUN_1402a70d8(uVar9,*(undefined8 *)(param_1 + 0x58),cVar10,param_5 == 0x191a,&local_e8,&local_d8
                  ,in_stack_fffffffffffffee8 & 0xffffffff00000000,*(undefined4 *)(param_1 + 0x30),0,
                  &local_c8,bVar1,0);
  }
  FUN_1400e19d4(param_1,fVar13,fVar12,param_4);
  return;
}
