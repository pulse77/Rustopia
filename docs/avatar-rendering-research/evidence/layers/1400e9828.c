
void FUN_1400e9828(ulonglong param_1,float param_2,float param_3,int param_4,undefined4 param_5,
                  int param_6,byte param_7,int param_8)

{
  byte bVar1;
  undefined2 uVar2;
  longlong *plVar3;
  bool bVar4;
  char cVar5;
  undefined4 uVar6;
  int iVar7;
  ulonglong uVar8;
  undefined8 uVar9;
  longlong lVar10;
  longlong lVar11;
  undefined8 uVar12;
  longlong *plVar13;
  ulonglong uVar14;
  undefined1 uVar15;
  ulonglong local_res8;
  undefined8 in_stack_ffffffffffffff30;
  undefined4 uVar16;
  float local_90;
  float local_8c;
  undefined4 local_80;
  float local_7c;
  float local_70;
  float local_6c;
  
  uVar8 = FUN_1400b8f08(*(undefined8 *)(param_1 + 8));
  uVar16 = (undefined4)((ulonglong)in_stack_ffffffffffffff30 >> 0x20);
  if ((uVar8 & 2) != 0) {
    return;
  }
  uVar8 = 0;
  if (*(char *)(*(longlong *)(param_1 + 8) + 0x125e) != '\0') {
    return;
  }
  if ((*(byte *)(*(longlong *)(param_1 + 8) + 0x1226) & 1) != 0) {
    return;
  }
  DAT_14040a8ac = DAT_14040a8ac + 1;
  bVar4 = false;
  lVar10 = *(longlong *)(param_1 + 8);
  plVar13 = *(longlong **)(lVar10 + 0x1600);
  uVar14 = (*(longlong *)(lVar10 + 0x1608) - (longlong)plVar13) + 7U >> 3;
  if (*(longlong **)(lVar10 + 0x1608) < plVar13) {
    uVar14 = uVar8;
  }
  if (uVar14 != 0) {
    do {
      plVar3 = (longlong *)*plVar13;
      if ((*(int *)((longlong)plVar3 + 0x1c) == param_4) && (param_4 != 0)) {
        in_stack_ffffffffffffff30 =
             CONCAT44((int)((ulonglong)in_stack_ffffffffffffff30 >> 0x20),param_6);
        (**(code **)(*plVar3 + 0x98))
                  (plVar3,param_2,param_3,param_4,param_5,in_stack_ffffffffffffff30,param_7,param_8)
        ;
        cVar5 = (**(code **)(*plVar3 + 0x138))(plVar3,2);
        if (cVar5 != '\0') {
          bVar4 = true;
        }
      }
      uVar16 = (undefined4)((ulonglong)in_stack_ffffffffffffff30 >> 0x20);
      plVar13 = plVar13 + 1;
      uVar8 = uVar8 + 1;
    } while (uVar8 != uVar14);
    if (bVar4) {
      return;
    }
  }
  uVar9 = FUN_1400a6ea0();
  uVar9 = FUN_1402a5bcc(uVar9,(longlong)param_4 & 0xffff,0);
  lVar10 = FUN_1400a20d8();
  local_res8 = param_1 & 0xffffffff00000000;
  lVar10 = (longlong)param_4 * 0x378 + *(longlong *)(lVar10 + 8);
  uVar6 = param_5;
  if ((*(int *)(lVar10 + 0x58) == 0x19) && (0xe0 < (byte)param_5)) {
    uVar6 = FUN_1400d9bdc((int)(float)*(int *)(lVar10 + 0x10c));
    uVar6 = FUN_1400905d4(uVar6,param_5,0x3f800000);
  }
  if ((*(int *)(*(longlong *)(param_1 + 8) + 0x15e4) != 0) && (0xe0 < (byte)uVar6)) {
    uVar6 = *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x15ec);
    DAT_14040a8ac = DAT_14040a8ac + 1;
  }
  lVar11 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8));
  cVar5 = FUN_14027c798(*(undefined2 *)(lVar11 + 6));
  if ((((cVar5 != '\0') &&
       (lVar11 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8)), *(short *)(lVar11 + 6) != 0x79e)) &&
      (lVar11 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8)), *(short *)(lVar11 + 6) != 0x18e8)) &&
     (lVar11 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8)), *(short *)(lVar11 + 6) != 0x1038)) {
    param_3 = param_3 + 2.0;
    DAT_14040a8ac = DAT_14040a8ac + 1;
    param_2 = param_2 - (float)(int)((uint)param_7 * -2 + 1);
    DAT_14040a8b0 = DAT_14040a8b0 + 9.0;
  }
  if ((*(int *)(lVar10 + 0x58) == 4) || (*(int *)(lVar10 + 0x58) == 7)) {
    lVar11 = FUN_1400a2050();
    local_res8 = CONCAT44((int)(param_1 >> 0x20),*(uint *)(lVar11 + 0x2ec) / 200) &
                 0xffffffff00000001;
  }
  if (param_4 == 0xd88) {
    cVar5 = FUN_1400ace28(*(undefined8 *)(param_1 + 8),0x1b54);
    if ((((((cVar5 != '\0') ||
           (lVar11 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8)), *(short *)(lVar11 + 6) == 0x1360))
          || ((lVar11 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8)),
              *(short *)(lVar11 + 6) == 0x1458 ||
              (((lVar11 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8)),
                *(short *)(lVar11 + 6) == 0x1f3a ||
                (lVar11 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8)),
                *(short *)(lVar11 + 6) == 0x15c8)) ||
               (lVar11 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8)),
               *(short *)(lVar11 + 6) == 0x15a8)))))) ||
         ((lVar11 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8)), *(short *)(lVar11 + 6) == 0x15b2 ||
          (lVar11 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8)), *(short *)(lVar11 + 6) == 0x15b6)))
         ) || (lVar11 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8)),
              *(short *)(lVar11 + 6) == 0x15ba)) ||
       ((((lVar11 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8)), *(short *)(lVar11 + 6) == 0x1eee ||
          (lVar11 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8)), *(short *)(lVar11 + 6) == 0x15ce))
         || ((lVar11 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8)), *(short *)(lVar11 + 6) == 0x1be8
             || ((((lVar11 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8)),
                   *(short *)(lVar11 + 6) == 0x15be ||
                   (lVar11 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8)),
                   *(short *)(lVar11 + 6) == 0x15ba)) ||
                  (lVar11 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8)),
                  *(short *)(lVar11 + 6) == 0x1d5e)) ||
                 ((lVar11 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8)),
                  *(short *)(lVar11 + 6) == 0x1d6a ||
                  (lVar11 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8)),
                  *(short *)(lVar11 + 6) == 0x1e4c)))))))) ||
        ((lVar11 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8)), *(short *)(lVar11 + 6) == 0x212e ||
         ((lVar11 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8)), *(short *)(lVar11 + 6) == 0x1e52 ||
          ((lVar11 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8)), 0x205f < *(ushort *)(lVar11 + 6)
           && (lVar11 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8)),
              *(ushort *)(lVar11 + 6) < 0x2067)))))))))) goto LAB_1400e9d7f;
    iVar7 = FUN_1402d3d58();
    if (iVar7 % 100 == 0x57) {
      DAT_14040a8b0 = DAT_14040a8b0 + (float)(int)DAT_14040a8a8;
    }
    param_8 = -1;
    if ((10.0 < ABS(*(float *)(*(longlong *)(param_1 + 8) + 0x1238))) &&
       (lVar11 = FUN_1400a2050(), ((ulonglong)*(uint *)(lVar11 + 0x2ec) / 200 & 1) != 0)) {
      local_res8 = CONCAT44(local_res8._4_4_,1);
      goto LAB_1400e9d2f;
    }
  }
  else {
LAB_1400e9d2f:
    if ((param_4 - 0x714U < 9) &&
       (bVar1 = *(byte *)(*(longlong *)(param_1 + 8) + 0x1354), bVar1 != 0xff)) {
      param_4 = (uint)bVar1 * 2 + 0x714;
      DAT_14040a8ac = DAT_14040a8ac - ((int)DAT_14040a8a8 + (int)DAT_14040a8b0);
      lVar10 = FUN_1400a20d8();
      lVar10 = (longlong)param_4 * 0x378 + *(longlong *)(lVar10 + 8);
    }
LAB_1400e9d7f:
    if (param_8 != -1) {
      if (param_8 < 2) {
        if ((param_4 == 0) && ((*(uint *)(*(longlong *)(param_1 + 8) + 0x1224) >> 2 & 1) != 0)) {
          return;
        }
        if (*(char *)(*(longlong *)(param_1 + 8) + 0x1267) != '\0') {
          return;
        }
        if (param_6 == 0) {
          DAT_14040a8b0 = DAT_14040a8b0 + 273959.0;
          param_6 = *(int *)(param_1 + 0x38);
        }
        lVar10 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8));
        uVar2 = *(undefined2 *)(lVar10 + 4);
        uVar9 = FUN_1400a20d8();
        lVar10 = FUN_140278860(uVar9,uVar2);
        if ((lVar10 != 0) && (*(int *)(lVar10 + 0x58) == 0x19)) {
          uVar6 = FUN_1400d9bdc((int)(float)*(int *)(lVar10 + 0x10c));
          param_6 = FUN_1400905d4(uVar6,param_6,0x3f800000);
        }
        cVar5 = FUN_1400ace28(*(undefined8 *)(param_1 + 8),0x1b54);
        if (cVar5 != '\0') {
          return;
        }
        cVar5 = FUN_1400ace28(*(undefined8 *)(param_1 + 8),0x1be8);
        if (cVar5 != '\0') {
          return;
        }
        cVar5 = FUN_1400ace28(*(undefined8 *)(param_1 + 8),0x1eee);
        if (cVar5 != '\0') {
          return;
        }
        FUN_1400e0dac(param_1,param_2,param_3,param_6,param_7,CONCAT44(uVar16,param_8));
        return;
      }
      if ((param_4 == 0) && ((*(uint *)(*(longlong *)(param_1 + 8) + 0x1224) >> 2 & 1) != 0)) {
        return;
      }
      if (*(char *)(*(longlong *)(param_1 + 8) + 0x1267) != '\0') {
        return;
      }
      if (param_6 == 0) {
        param_6 = *(int *)(param_1 + 0x38);
        DAT_14040a8b0 = DAT_14040a8b0 + 263674.0;
      }
      local_80 = *(undefined4 *)(param_1 + 0x48);
      local_7c = *(float *)(param_1 + 0x4c);
      local_70 = 0.0;
      local_6c = 0.0;
      local_8c = local_7c * 8.0 + param_3;
      local_90 = param_2;
      uVar12 = FUN_1401b4b80();
      uVar9 = *(undefined8 *)(param_1 + 0xa8);
      uVar15 = 1;
      goto LAB_1400ea002;
    }
    if (param_4 == 0) {
      return;
    }
  }
  uVar8 = local_res8;
  if (((*(uint *)(lVar10 + 0x58) < 0x28) &&
      ((0xc008500000U >> ((longlong)*(int *)(lVar10 + 0x58) & 0x3fU) & 1) != 0)) &&
     (0xe0 < (byte)uVar6)) {
    lVar11 = FUN_1400a20d8();
    uVar8 = (longlong)(param_4 + 1) * 0x378 + *(longlong *)(lVar11 + 8);
    uVar6 = FUN_1400905d4(*(undefined4 *)(uVar8 + 0xc4),param_5,0x3f800000);
  }
  local_80 = *(undefined4 *)(param_1 + 0x48);
  local_7c = *(float *)(param_1 + 0x4c);
  bVar1 = *(byte *)(lVar10 + 0x60);
  local_90 = 0.0;
  local_8c = 0.0;
  uVar15 = *(undefined1 *)(lVar10 + 0x61);
  local_70 = param_2;
  local_6c = param_3;
  uVar12 = FUN_1401b4b80();
  FUN_1402a70d8(uVar12,uVar9,(uint)bVar1 + (int)local_res8,uVar15,&local_70,&local_80,2,uVar6,0,
                &local_90,param_7,0);
  DAT_14040a8ac = DAT_14040a8ac + 1;
  if (0x27 < *(uint *)(lVar10 + 0x58)) {
    return;
  }
  if ((0xc008500000U >> ((longlong)*(int *)(lVar10 + 0x58) & 0x3fU) & 1) == 0) {
    return;
  }
  if ((byte)uVar6 < 0xe1) {
    return;
  }
  param_6 = FUN_1400905d4(*(undefined4 *)(uVar8 + 200),param_5,0x3f800000);
  bVar1 = *(byte *)(lVar10 + 0x60);
  local_80 = *(undefined4 *)(param_1 + 0x48);
  local_7c = *(float *)(param_1 + 0x4c);
  local_70 = 0.0;
  local_6c = 0.0;
  uVar15 = *(undefined1 *)(lVar10 + 0x61);
  local_90 = param_2;
  local_8c = param_3;
  uVar12 = FUN_1401b4b80();
  param_8 = (uint)bVar1 + (int)local_res8 + 1;
LAB_1400ea002:
  FUN_1402a70d8(uVar12,uVar9,param_8,uVar15,&local_90,&local_80,2,param_6,0,&local_70,param_7,0);
  return;
}


