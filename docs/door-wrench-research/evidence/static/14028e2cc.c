
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_14028e2cc(longlong param_1,longlong param_2,int *param_3,char param_4,longlong param_5,
                  char param_6,short param_7)

{
  byte bVar1;
  short sVar2;
  char cVar3;
  undefined4 uVar4;
  longlong lVar5;
  undefined8 *puVar6;
  undefined8 uVar7;
  undefined1 auStack_c8 [32];
  longlong local_a8;
  char local_a0;
  longlong local_98;
  undefined8 local_88;
  void *local_80;
  undefined8 local_78 [3];
  ulonglong local_60;
  ulonglong local_58;
  
  local_88 = 0xfffffffffffffffe;
  local_58 = DAT_1403fff60 ^ (ulonglong)auStack_c8;
  sVar2 = *(short *)(param_1 + 4);
  bVar1 = *(byte *)(param_1 + 8);
  if (param_4 == '\0') {
    *(undefined2 *)(param_1 + 4) = *(undefined2 *)(*param_3 + param_2);
  }
  else {
    *(undefined2 *)(*param_3 + param_2) = *(undefined2 *)(param_1 + 4);
  }
  *param_3 = *param_3 + 2;
  if (param_4 == '\0') {
    *(undefined2 *)(param_1 + 6) = *(undefined2 *)(*param_3 + param_2);
  }
  else {
    *(undefined2 *)(*param_3 + param_2) = *(undefined2 *)(param_1 + 6);
  }
  *param_3 = *param_3 + 2;
  DAT_14050bde4 = DAT_14050bde4 + 8;
  if (param_4 == '\0') {
    *(undefined2 *)(param_1 + 0x5c) = *(undefined2 *)(*param_3 + param_2);
  }
  else {
    *(undefined2 *)(*param_3 + param_2) = *(undefined2 *)(param_1 + 0x5c);
  }
  *param_3 = *param_3 + 2;
  DAT_14050bde8 = DAT_14050bde8 + -353.357;
  if (param_4 == '\0') {
    *(undefined2 *)(param_1 + 8) = *(undefined2 *)(*param_3 + param_2);
  }
  else {
    *(undefined2 *)(*param_3 + param_2) = *(undefined2 *)(param_1 + 8);
  }
  *param_3 = *param_3 + 2;
  DAT_14050bde4 = DAT_14050bde4 + 0x22;
  if (param_4 == '\0') {
    lVar5 = FUN_1400a20d8();
    lVar5 = *(longlong *)(lVar5 + 0x10) - *(longlong *)(lVar5 + 8);
    lVar5 = SUB168(SEXT816(-0x6c657a3bf6c657a3) * SEXT816(lVar5),8) + lVar5;
    if ((int)(lVar5 >> 9) - (int)(lVar5 >> 0x3f) <= (int)(uint)*(ushort *)(param_1 + 4)) {
      puVar6 = (undefined8 *)FUN_1401b58e4(param_5,local_78);
      if (0xf < (ulonglong)puVar6[3]) {
        puVar6 = (undefined8 *)*puVar6;
      }
      FUN_1400999a8("Illegal item %d in %s",*(undefined2 *)(param_1 + 4),puVar6);
      if (0xf < local_60) {
        FUN_140004184(local_78[0],local_60 + 1,1);
      }
      *(undefined2 *)(param_1 + 4) = 0;
      DAT_14050bde4 = DAT_14050bde4 + 1;
      *(short *)(param_1 + 0x4a) = DAT_1403fd4e8 + *(short *)(param_1 + 8) + *(short *)(param_1 + 4)
      ;
      DAT_14050bde4 = DAT_14050bde4 - ((int)DAT_14050bde0 + (int)DAT_14050bde8);
    }
    lVar5 = FUN_1400a20d8();
    lVar5 = *(longlong *)(lVar5 + 0x10) - *(longlong *)(lVar5 + 8);
    lVar5 = SUB168(SEXT816(-0x6c657a3bf6c657a3) * SEXT816(lVar5),8) + lVar5;
    if ((int)(lVar5 >> 9) - (int)(lVar5 >> 0x3f) <= (int)(uint)*(ushort *)(param_1 + 6)) {
      DAT_14050bde8 = DAT_14050bde8 + 190761.0;
      puVar6 = (undefined8 *)FUN_1401b58e4(param_5,local_78);
      if (0xf < (ulonglong)puVar6[3]) {
        puVar6 = (undefined8 *)*puVar6;
      }
      FUN_1400999a8("Illegal item %d in %s",*(undefined2 *)(param_1 + 6),puVar6);
      if (0xf < local_60) {
        FUN_140004184(local_78[0],local_60 + 1,1);
      }
      *(undefined2 *)(param_1 + 6) = 0;
    }
  }
  if ((*(byte *)(param_1 + 8) >> 1 & 1) != 0) {
    if (param_4 == '\0') {
      *(undefined2 *)(param_1 + 0x5c) = *(undefined2 *)(*param_3 + param_2);
    }
    else {
      *(undefined2 *)(*param_3 + param_2) = *(undefined2 *)(param_1 + 0x5c);
    }
    *param_3 = *param_3 + 2;
  }
  if ((param_7 == 0) && (param_6 == '\0')) {
    if (param_4 != '\0') goto LAB_14028e5bb;
    if (*(short *)(param_1 + 4) == 0x1c8) {
      FUN_1400999a8("Found dice, removing");
      local_a8 = CONCAT71(local_a8._1_7_,1);
      FUN_14028db88(param_1,0,0,param_5);
      return;
    }
  }
  else if (param_4 != '\0') goto LAB_14028e5bb;
  local_a8 = CONCAT71(local_a8._1_7_,1);
  FUN_14028db88(param_1,*(undefined2 *)(param_1 + 4),*(undefined2 *)(param_1 + 0xe),param_5);
LAB_14028e5bb:
  if ((*(byte *)(param_1 + 8) & 1) != 0) {
    if (*(longlong *)(param_1 + 0x28) == 0) {
      local_80 = operator_new(0x148);
      uVar7 = 0;
      if (local_80 != (void *)0x0) {
        uVar7 = FUN_140293cb8(local_80);
      }
      *(undefined8 *)(param_1 + 0x28) = uVar7;
    }
    local_a0 = param_6;
    local_a8 = param_5;
    local_98 = param_1;
    FUN_14029404c(*(undefined8 *)(param_1 + 0x28),param_2,param_3,param_4);
    puVar6 = *(undefined8 **)(param_1 + 0x28);
    if ((*(char *)(puVar6 + 1) == '\0') && (param_4 == '\0')) {
      if (puVar6 != (undefined8 *)0x0) {
        (**(code **)*puVar6)(puVar6,1);
        *(undefined8 *)(param_1 + 0x28) = 0;
      }
      DAT_14050bde8 = DAT_14050bde8 + 3.0;
      *(ushort *)(param_1 + 8) = *(ushort *)(param_1 + 8) & 0xfffe;
      *(short *)(param_1 + 0x4a) = *(short *)(param_1 + 8) + DAT_1403fd4e8 + *(short *)(param_1 + 4)
      ;
    }
  }
  if (((sVar2 == 0x17c4) && (*(short *)(param_1 + 4) != 0x17c4)) &&
     (DAT_14050bde4 = DAT_14050bde4 + 0x5c, param_5 != 0)) {
    DAT_14050bde8 = DAT_14050bde8 + 277565.0;
    FUN_14029ac30(param_5,param_1);
    if (DAT_14050bde8 < 118.826) {
      DAT_14050bde4 = DAT_14050bde4 - DAT_14050bde0;
    }
  }
  if (((bVar1 >> 6 & 1) == (~(*(byte *)(param_1 + 8) >> 6) & 1)) || (*(int *)(param_1 + 0x70) == 0))
  {
    DAT_14050bde8 = DAT_14050bde8 + 0.0;
    cVar3 = FUN_14028eddc(param_1);
    if ((cVar3 != '\0') || (cVar3 = FUN_14028ee1c(param_1), cVar3 != '\0')) {
      uVar7 = FUN_1400a2050();
      uVar4 = FUN_1400077e8(uVar7);
      uVar4 = FUN_140008a88(uVar4);
      *(undefined4 *)(param_1 + 0x70) = uVar4;
    }
  }
  return;
}


