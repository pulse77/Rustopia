void FUN_1400ec338(longlong param_1,float param_2,float param_3,undefined4 param_4,byte param_5)

{
  longlong lVar1;
  uint uVar2;
  undefined8 uVar3;
  undefined8 uVar4;
  int iVar5;
  float fVar6;
  float local_98;
  float local_94;
  float local_88;
  float local_84;
  float local_78;
  float local_74;

  if (*(char *)(*(longlong *)(param_1 + 8) + 0x125e) == '\0') {
    uVar3 = FUN_1400a6ea0();
    uVar3 = FUN_1402a5bcc(uVar3,0x2c4,0);
    lVar1 = *(longlong *)(param_1 + 8);
    if ((*(int *)(lVar1 + 0x15e4) != 0) && (0xe0 < (byte)param_4)) {
      param_4 = *(undefined4 *)(lVar1 + 0x15ec);
    }
    if ((*(uint *)(lVar1 + 0x1224) >> 6 & 1) != 0) {
      local_84 = *(float *)(param_1 + 0x4c);
      local_88 = *(float *)(param_1 + 0x48);
      local_98 = 0.0;
      local_94 = 0.0;
      local_78 = param_2 + *(float *)(lVar1 + 0x12ac);
      local_74 = (param_3 - local_84 * 16.0) + *(float *)(lVar1 + 0x12b0);
      uVar4 = FUN_1401b4b80();
      FUN_1402a70d8(uVar4,uVar3,4,1,&local_78,&local_88,2,param_4,0,&local_98,param_5,0);
    }
    lVar1 = *(longlong *)(param_1 + 8);
    if ((*(uint *)(lVar1 + 0x1224) >> 7 & 1) != 0) {
      local_84 = *(float *)(param_1 + 0x4c);
      local_88 = *(float *)(param_1 + 0x48);
      local_78 = 0.0;
      local_74 = 0.0;
      local_98 = param_2 + *(float *)(lVar1 + 0x12ac);
      local_94 = (param_3 - local_84 * 16.0) + *(float *)(lVar1 + 0x12b0);
      uVar4 = FUN_1401b4b80();
      FUN_1402a70d8(uVar4,uVar3,5,1,&local_98,&local_88,2,param_4,0,&local_78,param_5,0);
    }
    if ((*(uint *)(*(longlong *)(param_1 + 8) + 0x1224) >> 0xd & 1) != 0) {
      iVar5 = *(int *)(*(longlong *)(param_1 + 8) + 0x1358);
      DAT_14040a8ac = DAT_14040a8ac + 6;
      if ((iVar5 == 6) && (uVar2 = FUN_140008a88(0), uVar2 % 300 < 100)) {
        iVar5 = 7;
      }
      local_78 = 0.0;
      local_74 = 0.0;
      local_88 = *(float *)(param_1 + 0x48);
      local_84 = *(float *)(param_1 + 0x4c);
      local_98 = param_2 + *(float *)(*(longlong *)(param_1 + 8) + 0x12ac);
      local_94 = (param_3 - (float)(iVar5 == 7)) + *(float *)(*(longlong *)(param_1 + 8) + 0x12b0);
      uVar3 = FUN_1401b4b80();
      FUN_1402a70d8(uVar3,*(undefined8 *)(param_1 + 0x78),6,0,&local_98,&local_88,2,param_4,0,
                    &local_78,param_5,0);
    }
    lVar1 = *(longlong *)(param_1 + 8);
    if (*(char *)(lVar1 + 0x1294) == '\x17') {
      fVar6 = 1.0;
      if ((*(byte *)(lVar1 + 0x12d1) & 0xfd) == 0) {
        fVar6 = 1.0 - (*(float *)(lVar1 + 0x12c4) - 270.0) / 90.0;
        if ((1.0 < fVar6) || (fVar6 < 0.0)) {
          fVar6 = 0.0;
        }
        if (fVar6 <= 0.0) {
          return;
        }
      }
      fVar6 = fVar6 * *(float *)(param_1 + 0x48);
      uVar3 = FUN_1400a6ea0();
      uVar3 = FUN_1402a5bcc(uVar3,0x10a0,0);
      local_78 = 0.0;
      local_74 = 0.0;
      local_94 = ((1.0 - fVar6) * 10.0 - 10.0) * *(float *)(param_1 + 0x4c) + param_3;
      local_98 = (*(float *)(param_1 + 0x48) * 8.0 + param_2) -
                 *(float *)(param_1 + 0x48) * 16.0 * (float)param_5;
      local_88 = fVar6;
      local_84 = fVar6;
      uVar4 = FUN_1401b4b80();
      FUN_1402a70d8(uVar4,uVar3,4,3,&local_98,&local_88,1,param_4,0,&local_78,param_5,0);
    }
  }
  return;
}
