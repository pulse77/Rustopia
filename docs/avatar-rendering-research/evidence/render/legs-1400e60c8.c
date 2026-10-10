
void FUN_1400e60c8(longlong param_1,float param_2,float param_3,undefined4 param_4,byte param_5)

{
  short sVar1;
  uint uVar2;
  char cVar3;
  byte bVar4;
  char cVar5;
  longlong lVar6;
  undefined8 uVar7;
  undefined8 uVar8;
  longlong lVar9;
  undefined4 uVar10;
  float fVar11;
  undefined1 local_res8 [8];
  ulonglong in_stack_ffffffffffffff18;
  ulonglong in_stack_ffffffffffffff28;
  undefined4 uVar12;
  float local_a8;
  float local_a4;
  float local_98;
  float local_94;
  float local_88;
  float local_84;
  
  if (*(char *)(*(longlong *)(param_1 + 8) + 0x125e) == '\0') {
    lVar6 = FUN_1400ad08c();
    if (*(short *)(lVar6 + 2) == 0) {
      cVar5 = '\0';
      if (*(short *)(lVar6 + 4) != 0) {
        cVar5 = '\x02';
      }
    }
    else {
      cVar5 = (-(*(short *)(lVar6 + 4) != 0) & 2U) + 1;
    }
    uVar10 = 0;
    cVar3 = FUN_14027bb60(*(undefined2 *)(lVar6 + 6));
    if (((((((((cVar3 != '\0') && (cVar3 = FUN_14027bfd0(*(undefined2 *)(lVar6 + 6)), cVar3 == '\0')
              ) && (*(char *)(*(longlong *)(param_1 + 8) + 0x1267) == '\0')) &&
            (((*(byte *)(*(longlong *)(param_1 + 8) + 0x1226) & 1) == 0 &&
             (sVar1 = *(short *)(lVar6 + 6), sVar1 != 0xc02)))) && (sVar1 != 0x1048)) &&
          (((((sVar1 != 0x139e && (sVar1 != 0x145c)) &&
             ((sVar1 != 0x1214 && (((sVar1 != 0x1360 && (sVar1 != 0x1f3a)) && (sVar1 != 0x1458))))))
            && (sVar1 != 0x1b54)) &&
           ((0x26 < (ushort)(sVar1 + 0xea58U) ||
            ((0x4100444401U >> ((ulonglong)(ushort)(sVar1 + 0xea58U) & 0x3f) & 1) == 0)))))) &&
         (((sVar1 != 0x1be8 && ((sVar1 != 0x1bce && (sVar1 != 0x1d5e)))) && (sVar1 != 0x1d6a)))) &&
        ((sVar1 != 0x1e4c && (sVar1 != 0x1e52)))) ||
       (((*(short *)(lVar6 + 4) == 0xd88 ||
         (((*(short *)(lVar6 + 4) == 0x1896 || (*(short *)(lVar6 + 4) == 0x18f0)) ||
          (*(short *)(lVar6 + 6) == 0x1f52)))) &&
        ((*(byte *)(*(longlong *)(param_1 + 8) + 0x1226) & 1) == 0)))) {
      uVar10 = 1;
    }
    uVar2 = *(uint *)(*(longlong *)(param_1 + 8) + 0x1224);
    if (((uVar2 >> 5 & 1) == 0) && ((uVar2 >> 2 & 1) == 0)) {
      DAT_14040a8b0 = DAT_14040a8b0 + 6859.22;
      uVar8 = *(undefined8 *)(param_1 + 8);
      uVar7 = FUN_1400eff7c(param_1,*(undefined8 *)(param_1 + 0x50),local_res8,0,
                            in_stack_ffffffffffffff18 & 0xffffffffffffff00,lVar6,uVar8);
      uVar12 = (undefined4)((ulonglong)uVar8 >> 0x20);
      local_98 = *(float *)(param_1 + 0x48);
      local_94 = *(float *)(param_1 + 0x4c);
      local_a8 = 0.0;
      local_a4 = 0.0;
      local_88 = param_2;
      local_84 = param_3;
      uVar8 = FUN_1401b4b80();
      in_stack_ffffffffffffff28 = CONCAT44(uVar12,2);
      FUN_1402a70d8(uVar8,uVar7,cVar5,uVar10,&local_88,&local_98,in_stack_ffffffffffffff28,param_4,0
                    ,&local_a8,param_5,0);
    }
    if ((*(int *)(param_1 + 0x34) == 0) &&
       ((*(uint *)(*(longlong *)(param_1 + 8) + 0x1224) >> 2 & 1) != 0)) {
      uVar8 = FUN_1400a6e70();
      lVar9 = FUN_1401a9618(uVar8);
      if (lVar9 != 0) {
        uVar8 = FUN_1400a6e70();
        lVar9 = FUN_1401a9618(uVar8);
        if ((*(char *)(lVar9 + 0x221) != '\0') || (*(char *)(lVar9 + 0x222) != '\0')) {
          uVar8 = FUN_1400a6e70();
          lVar9 = FUN_1401a9618(uVar8);
          uVar10 = (undefined4)(in_stack_ffffffffffffff28 >> 0x20);
          if ((*(byte *)(lVar9 + 0x230) & 1) != 0) {
            local_88 = 0.0;
            local_84 = 0.0;
            DAT_14040a8ac = DAT_14040a8ac - ((int)DAT_14040a8a8 + (int)DAT_14040a8b0);
            local_98 = *(float *)(param_1 + 0x48);
            local_94 = *(float *)(param_1 + 0x4c);
            local_a4 = param_3 - 16.0;
            local_a8 = param_2;
            uVar8 = FUN_1401b4b80();
            in_stack_ffffffffffffff28 = CONCAT44(uVar10,2);
            FUN_1402a70d8(uVar8,*(undefined8 *)(param_1 + 0x58),0,0,&local_a8,&local_98,
                          in_stack_ffffffffffffff28,0xff01f264,0,&local_88,param_5,0);
          }
        }
      }
    }
    bVar4 = FUN_1400b8f08(*(undefined8 *)(param_1 + 8));
    if (((((bVar4 & 2) == 0) &&
         (uVar2 = *(uint *)(*(longlong *)(param_1 + 8) + 0x1224), (uVar2 >> 2 & 1) == 0)) &&
        (((*(short *)(lVar6 + 4) != 0xd88 &&
          ((*(short *)(lVar6 + 6) != 0x1f52 && (*(short *)(lVar6 + 4) != 0x1896)))) ||
         ((uVar2 >> 0x10 & 1) != 0)))) &&
       ((((cVar5 = FUN_14027bb60(*(undefined2 *)(lVar6 + 6)), cVar5 == '\0' ||
          ((*(byte *)(*(longlong *)(param_1 + 8) + 0x1226) & 1) != 0)) ||
         ((cVar5 = FUN_14027bfd0(*(undefined2 *)(lVar6 + 6)), cVar5 != '\0' &&
          ((*(short *)(lVar6 + 6) != 0xa0e && (*(short *)(lVar6 + 6) != 0xc9e)))))) ||
        (*(short *)(lVar6 + 6) == 0xc02)))) {
      fVar11 = *(float *)(*(longlong *)(param_1 + 8) + 0x12bc) + 2.0;
      if ((((*(byte *)(*(longlong *)(param_1 + 8) + 0x1226) & 1) == 0) &&
          ((cVar5 = FUN_14027bfd0(*(undefined2 *)(lVar6 + 6)), cVar5 != '\0' ||
           (*(short *)(lVar6 + 6) == 0xc02)))) ||
         ((cVar5 = FUN_14027c020(*(undefined2 *)(lVar6 + 10)), cVar5 != '\0' &&
          (*(char *)(*(longlong *)(param_1 + 8) + 0x1267) == '\0')))) {
        fVar11 = fVar11 + 1.0;
      }
      if (0.0 < fVar11) {
        local_98 = *(float *)(param_1 + 0x48);
        local_88 = 0.0;
        local_84 = 0.0;
        local_94 = fVar11 * *(float *)(param_1 + 0x4c);
        local_a8 = (float)param_5 * local_98 * 8.0 + (param_2 - local_98 * 8.0);
        local_a4 = param_3 - *(float *)(param_1 + 0x4c) * 4.0;
        uVar8 = FUN_1401b4b80();
        in_stack_ffffffffffffff28 = in_stack_ffffffffffffff28 & 0xffffffff00000000;
        FUN_1402a70d8(uVar8,*(undefined8 *)(param_1 + 0x90),0,0,&local_a8,&local_98,
                      in_stack_ffffffffffffff28,param_4,0,&local_88,param_5,0);
      }
      fVar11 = *(float *)(*(longlong *)(param_1 + 8) + 0x12b4) + 2.0;
      if ((((*(byte *)(*(longlong *)(param_1 + 8) + 0x1226) & 1) == 0) &&
          ((cVar5 = FUN_14027bfd0(*(undefined2 *)(lVar6 + 6)), cVar5 != '\0' ||
           (*(short *)(lVar6 + 6) == 0xc02)))) ||
         ((cVar5 = FUN_14027c020(*(undefined2 *)(lVar6 + 10)), cVar5 != '\0' &&
          (*(char *)(*(longlong *)(param_1 + 8) + 0x1267) == '\0')))) {
        fVar11 = fVar11 + 1.0;
      }
      if (0.0 < fVar11) {
        local_98 = *(float *)(param_1 + 0x48);
        local_88 = 0.0;
        local_84 = 0.0;
        local_94 = *(float *)(param_1 + 0x4c) * fVar11;
        local_a4 = param_3 - *(float *)(param_1 + 0x4c) * 4.0;
        local_a8 = param_2 - local_98 * 8.0 * (float)param_5;
        uVar8 = FUN_1401b4b80();
        FUN_1402a70d8(uVar8,*(undefined8 *)(param_1 + 0x90),1,0,&local_a8,&local_98,
                      in_stack_ffffffffffffff28 & 0xffffffff00000000,param_4,0,&local_88,param_5,0);
      }
    }
  }
  return;
}


