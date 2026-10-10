
void FUN_1400e0e6c(longlong param_1,float param_2,float param_3,undefined4 param_4,
                  undefined4 param_5,byte param_6,undefined4 *param_7)

{
  float fVar1;
  ushort uVar2;
  int iVar3;
  byte bVar4;
  undefined4 *puVar5;
  char cVar6;
  undefined4 uVar7;
  undefined4 uVar8;
  undefined8 uVar9;
  longlong lVar10;
  longlong lVar11;
  int iVar12;
  float fVar13;
  float fVar14;
  float local_b8;
  float local_b4;
  undefined4 local_b0;
  undefined4 local_a8;
  undefined4 local_a4;
  float local_98;
  float local_94;
  
  puVar5 = param_7;
  bVar4 = param_6;
  if (DAT_14040a8b0 < 117.235) {
    DAT_14040a8ac = DAT_14040a8ac - DAT_14040a8a8;
  }
  local_b8 = 0.0;
  local_a8 = *param_7;
  local_a4 = param_7[1];
  local_b4 = 1.0;
  fVar14 = (float)param_6;
  fVar13 = (float)(int)((uint)param_6 * -2 + 1);
  local_98 = (param_2 - *(float *)(param_1 + 0x48) * 7.0) +
             *(float *)(param_1 + 0x48) * 14.0 * fVar14;
  local_94 = param_3 - *(float *)(param_1 + 0x4c) * 14.0;
  fVar1 = *(float *)(*(longlong *)(param_1 + 8) + 0x12c8);
  uVar9 = FUN_1401b4b80();
  FUN_1402a70d8(uVar9,*(undefined8 *)(param_1 + 0x60),0,0,&local_98,&local_a8,5,param_4,
                fVar13 * fVar1,&local_b8,bVar4,0);
  uVar8 = param_5;
  if (0xe0 < (byte)param_5) {
    lVar10 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8));
    if (*(short *)(lVar10 + 2) != 0) {
      DAT_14040a8b0 = DAT_14040a8b0 + 2.0;
      lVar10 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8));
      uVar2 = *(ushort *)(lVar10 + 2);
      lVar10 = FUN_1400a20d8();
      lVar11 = (ulonglong)uVar2 * 0x378 + *(longlong *)(lVar10 + 8);
      iVar12 = *(int *)(lVar11 + 8);
      lVar10 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8));
      if ((*(short *)(lVar10 + 2) == 0x13e0) &&
         ((*(byte *)(*(longlong *)(param_1 + 8) + 0x1226) & 1) != 0)) {
        iVar12 = 1;
      }
      if (iVar12 != 1) {
        DAT_14040a8b0 = DAT_14040a8b0 + 7.0;
        if (*(int *)(lVar11 + 0x58) == 0x19) {
          uVar7 = FUN_1400d9bdc((int)(float)*(int *)(lVar11 + 0x10c));
          uVar8 = FUN_1400905d4(uVar7,uVar8,0x3f800000);
        }
        lVar10 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8));
        uVar2 = *(ushort *)(lVar10 + 2);
        lVar10 = FUN_1400a20d8();
        lVar11 = ((ulonglong)uVar2 + 1) * 0x378 + *(longlong *)(lVar10 + 8);
        param_5 = FUN_1400905d4(*(undefined4 *)(lVar11 + 0xc4),uVar8,0x3f800000);
        lVar10 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8));
        if ((*(short *)(lVar10 + 2) == 0x1aec) &&
           ((*(byte *)(*(longlong *)(param_1 + 8) + 0x1226) & 1) == 0)) {
          local_b8 = 0.0;
          local_b4 = 0.0;
          local_b0 = 0;
          FUN_14011dd10(*(longlong *)(param_1 + 8),&param_5,&local_b8);
        }
        local_a8 = *puVar5;
        local_a4 = puVar5[1];
        local_98 = 0.0;
        lVar10 = *(longlong *)(param_1 + 0xe0);
        local_94 = 1.0;
        local_b8 = (param_2 - *(float *)(param_1 + 0x48) * 7.0) +
                   *(float *)(param_1 + 0x48) * 14.0 * fVar14;
        local_b4 = param_3 - *(float *)(param_1 + 0x4c) * 14.0;
        fVar1 = *(float *)(*(longlong *)(param_1 + 8) + 0x12c8);
        iVar3 = *(int *)(lVar10 + 0x80);
        uVar9 = FUN_1401b4b80();
        FUN_1402a70d8(uVar9,lVar10,(longlong)iVar12 % (longlong)iVar3 & 0xffffffff,
                      (longlong)iVar12 / (longlong)iVar3 & 0xffffffff,&local_b8,&local_a8,1,param_5,
                      fVar13 * fVar1,&local_98,param_6,0);
        cVar6 = FUN_14027d68c(iVar12);
        if (cVar6 != '\0') {
          local_98 = 0.0;
          local_a8 = *param_7;
          local_a4 = param_7[1];
          local_94 = 1.0;
          local_b4 = param_3 - *(float *)(param_1 + 0x4c) * 14.0;
          local_b8 = (param_2 - *(float *)(param_1 + 0x48) * 7.0) +
                     *(float *)(param_1 + 0x48) * 14.0 * fVar14;
          fVar1 = *(float *)(*(longlong *)(param_1 + 8) + 0x12c8);
          iVar3 = *(int *)(*(longlong *)(param_1 + 0xe0) + 0x80);
          uVar8 = FUN_1400905d4(*(undefined4 *)(lVar11 + 200),uVar8,0x3f800000);
          uVar9 = FUN_1401b4b80();
          FUN_1402a70d8(uVar9,*(undefined8 *)(param_1 + 0xe0),
                        (longlong)(iVar12 + 1) % (longlong)iVar3 & 0xffffffff,
                        (longlong)(iVar12 + 1) / (longlong)iVar3 & 0xffffffff,&local_b8,&local_a8,1,
                        uVar8,fVar13 * fVar1,&local_98,param_6,0);
        }
      }
    }
  }
  return;
}


