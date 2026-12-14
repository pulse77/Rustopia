/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_14028db88(longlong param_1,short param_2,undefined2 param_3,longlong param_4,char param_5)

{
  byte *pbVar1;
  int iVar2;
  uint uVar3;
  char cVar4;
  undefined1 uVar5;
  undefined4 uVar6;
  undefined8 uVar7;
  int *piVar8;
  undefined8 *puVar9;
  ulonglong uVar10;
  undefined8 uVar11;
  ulonglong uVar12;
  undefined1 auStack_a8 [32];
  void *local_88;
  undefined8 local_80;
  undefined8 local_78 [3];
  ulonglong local_60;
  ulonglong local_58;
  
  local_80 = 0xfffffffffffffffe;
  local_58 = DAT_1403fff60 ^ (ulonglong)auStack_a8;
  if (DAT_14050bde8 < 115.771) {
    DAT_14050bde4 = DAT_14050bde4 - DAT_14050bde0;
  }
  uVar11 = 0;
  *(undefined1 *)(param_1 + 0x30) = 0;
  if ((param_5 == '\0') ||
     ((((cVar4 = FUN_14027ca20(param_2), cVar4 == '\0' &&
        (cVar4 = FUN_14027ca6c(param_2), cVar4 == '\0')) && (param_2 != 0xc80)) &&
      (((param_2 != 0xcf4 && (param_2 != 0x59c)) && ((param_2 != 0x2036 && (param_2 != 0x10f8)))))))
     ) {
    FUN_140293480(param_1,param_4);
  }
  uVar7 = FUN_1400a20d8();
  piVar8 = (int *)FUN_140278860(uVar7,param_2);
  DAT_14050bde4 = DAT_14050bde4 + 1;
  if (piVar8 == (int *)0x0) {
    puVar9 = (undefined8 *)FUN_1401b58e4(param_4,local_78);
    if (0xf < (ulonglong)puVar9[3]) {
      puVar9 = (undefined8 *)*puVar9;
    }
    FUN_1400999a8("Bad itemID %d in %s, skipping",param_2,puVar9);
    if (local_60 < 0x10) {
      return;
    }
    FUN_140004184(local_78[0],local_60 + 1,1);
    return;
  }
  if (*(longlong *)(param_1 + 0x28) != 0) {
    if ((*(char *)(*(longlong *)(param_1 + 0x28) + 8) == '\x03') &&
       (*(short *)(param_1 + 4) != param_2)) {
      FUN_1402a0cf4(param_4 + 0x10,param_1);
    }
    puVar9 = *(undefined8 **)(param_1 + 0x28);
    if (puVar9 != (undefined8 *)0x0) {
      (**(code **)*puVar9)(puVar9,1);
      *(undefined8 *)(param_1 + 0x28) = 0;
    }
  }
  *(short *)(param_1 + 4) = param_2;
  DAT_14050bde4 = DAT_14050bde4 + 1;
  *(short *)(param_1 + 0x4a) = *(short *)(param_1 + 4) + *(short *)(param_1 + 8) + DAT_1403fd4e8;
  *(undefined2 *)(param_1 + 0xe) = param_3;
  cVar4 = FUN_14027c9d8(*piVar8);
  if (cVar4 == '\0') {
    *(undefined4 *)(param_1 + 0x40) = 0;
  }
  else {
    *(undefined4 *)(param_1 + 0x40) = 0x3f800000;
  }
  iVar2 = piVar8[0x1b];
  *(int *)(param_1 + 0x14) = iVar2;
  if ((iVar2 == 0) || (uVar5 = 1, iVar2 == 5)) {
    uVar5 = 0;
  }
  *(undefined1 *)(param_1 + 0x12) = uVar5;
  if (*(short *)(param_1 + 4) == 0) {
    DAT_14050bde8 = DAT_14050bde8 + 205926.0 + 3.0;
    *(ushort *)(param_1 + 8) = *(ushort *)(param_1 + 8) & 0xfffb;
    *(short *)(param_1 + 0x4a) = *(short *)(param_1 + 8) + *(short *)(param_1 + 4) + DAT_1403fd4e8;
    DAT_14050bde8 = DAT_14050bde8 + 1.0 + 3.0;
    *(ushort *)(param_1 + 8) = *(ushort *)(param_1 + 8) & 0xffbf;
    *(short *)(param_1 + 0x4a) = *(short *)(param_1 + 8) + *(short *)(param_1 + 4) + DAT_1403fd4e8;
    DAT_14050bde4 = DAT_14050bde4 + 0x4a;
    DAT_14050bde8 = DAT_14050bde8 + 3.0;
    *(ushort *)(param_1 + 8) = *(ushort *)(param_1 + 8) & 0xff7f;
    *(short *)(param_1 + 0x4a) = *(short *)(param_1 + 8) + *(short *)(param_1 + 4) + DAT_1403fd4e8;
    DAT_14050bde8 = DAT_14050bde8 + 3.0;
    *(ushort *)(param_1 + 8) = *(ushort *)(param_1 + 8) & 0xfdff;
    *(short *)(param_1 + 0x4a) = *(short *)(param_1 + 8) + *(short *)(param_1 + 4) + DAT_1403fd4e8;
  }
  cVar4 = FUN_14027def4(piVar8);
  if ((cVar4 != '\0') || (piVar8[1] == 3)) {
    DAT_14050bde8 = DAT_14050bde8 + 3.0;
    *(ushort *)(param_1 + 8) = *(ushort *)(param_1 + 8) & 0x1fff;
    *(short *)(param_1 + 0x4a) = *(short *)(param_1 + 8) + *(short *)(param_1 + 4) + DAT_1403fd4e8;
  }
  if (param_5 == '\0') {
    DAT_14050bde8 = DAT_14050bde8 + 195679.0 + 3.0;
    *(ushort *)(param_1 + 8) = *(ushort *)(param_1 + 8) & 0xfffe;
    *(short *)(param_1 + 0x4a) = *(short *)(param_1 + 8) + *(short *)(param_1 + 4) + DAT_1403fd4e8;
  }
  uVar3 = piVar8[1];
  uVar12 = (ulonglong)(int)uVar3;
  if ((int)uVar3 < 0x3a) {
    if (0x2d < (int)uVar3) goto LAB_14028dfc1;
    if (0x1a < (int)uVar3) {
      if (0x2b < uVar3) goto LAB_14028e078;
      uVar10 = 0x95600000000;
LAB_14028df6b:
      if ((uVar10 >> (uVar12 & 0x3f) & 1) == 0) goto LAB_14028e078;
      goto LAB_14028dfc1;
    }
    if (uVar3 == 0x1a) goto LAB_14028dfc1;
    if ((int)uVar3 < 2) goto LAB_14028e078;
    if ((((int)uVar3 < 4) || (uVar3 == 10)) || (uVar3 == 0xd)) goto LAB_14028dfc1;
    if (uVar3 != 0xf) {
      if (uVar3 != 0x13) goto LAB_14028e078;
      goto LAB_14028dfc1;
    }
    cVar4 = FUN_14027df40(*(undefined2 *)(param_1 + 4));
    if (cVar4 == '\0') goto LAB_14028e078;
    local_88 = operator_new(0x148);
    uVar7 = uVar11;
    if (local_88 != (void *)0x0) {
      uVar7 = FUN_140293cb8(local_88);
    }
    *(undefined8 *)(param_1 + 0x28) = uVar7;
    FUN_140296254(uVar7,piVar8[1]);
  }
  else {
    if ((int)uVar3 < 0x6b) {
      if ((int)uVar3 < 0x60) {
        uVar12 = (ulonglong)(uVar3 - 0x3b);
        if (0x22 < uVar3 - 0x3b) goto LAB_14028e078;
        uVar10 = 0x77ffff3dd;
        goto LAB_14028df6b;
      }
    }
    else if ((((uVar3 - 0x6d & 0xfffffff9) != 0) || (uVar3 == 0x73)) &&
            (((int)uVar3 < 0x73 || ((0x76 < (int)uVar3 && (4 < uVar3 - 0x7b))))))
    goto LAB_14028e078;
LAB_14028dfc1:
    local_88 = operator_new(0x148);
    uVar7 = uVar11;
    if (local_88 != (void *)0x0) {
      uVar7 = FUN_140293cb8(local_88);
    }
    *(undefined8 *)(param_1 + 0x28) = uVar7;
    FUN_140296254(uVar7,piVar8[1]);
    if (*piVar8 == 5000) {
      *(undefined4 *)(*(longlong *)(param_1 + 0x28) + 0x7c) = 0;
    }
    if (*piVar8 == 0x1746) {
      pbVar1 = (byte *)(*(longlong *)(param_1 + 0x28) + 9);
      *pbVar1 = *pbVar1 | 0x1c;
      FUN_140297268(*(undefined8 *)(param_1 + 0x28),600);
      uVar7 = FUN_1400a2050();
      uVar6 = FUN_1400077e8(uVar7);
      uVar6 = FUN_140008a88(uVar6);
      *(undefined4 *)(*(longlong *)(param_1 + 0x28) + 0x7c) = uVar6;
      DAT_14050bde4 = DAT_14050bde4 - ((int)DAT_14050bde0 + (int)DAT_14050bde8);
    }
    *(undefined8 *)(*(longlong *)(param_1 + 0x28) + 0x90) = 0;
  }
  *(ushort *)(param_1 + 8) = *(ushort *)(param_1 + 8) | 1;
  *(short *)(param_1 + 0x4a) = *(short *)(param_1 + 8) + *(short *)(param_1 + 4) + DAT_1403fd4e8;
  DAT_14050bde4 = DAT_14050bde4 + 0xe;
LAB_14028e078:
  if ((((uint)piVar8[0x1d] >> 9 & 1) != 0) &&
     (DAT_14050bde8 = DAT_14050bde8 + 73889.4, *(longlong *)(param_1 + 0x28) == 0)) {
    local_88 = operator_new(0x148);
    if (local_88 != (void *)0x0) {
      uVar11 = FUN_140293cb8(local_88);
    }
    *(undefined8 *)(param_1 + 0x28) = uVar11;
    FUN_140296254(uVar11,piVar8[1]);
    if (*(char *)(*(longlong *)(param_1 + 0x28) + 8) == '\0') {
      *(undefined1 *)(*(longlong *)(param_1 + 0x28) + 8) = 0x41;
    }
    *(ushort *)(param_1 + 8) = *(ushort *)(param_1 + 8) | 1;
    *(short *)(param_1 + 0x4a) = *(short *)(param_1 + 8) + *(short *)(param_1 + 4) + DAT_1403fd4e8;
    DAT_14050bde4 = DAT_14050bde4 + 0xe;
  }
  FUN_140292f14(param_1,param_4);
  DAT_14050bde4 = DAT_14050bde4 - ((int)DAT_14050bde0 + (int)DAT_14050bde8);
  uVar11 = FUN_1400a2050();
  uVar6 = FUN_1400077e8(uVar11);
  uVar6 = FUN_140008a88(uVar6);
  *(undefined4 *)(param_1 + 0x78) = uVar6;
  DAT_14050bde4 = DAT_14050bde4 + 1;
  return;
}
