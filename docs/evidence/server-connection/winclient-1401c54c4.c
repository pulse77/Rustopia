
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Removing unreachable block (ram,0x0001401c55f7) */

undefined8
FUN_1401c54c4(longlong param_1,undefined8 *param_2,undefined4 param_3,undefined8 *param_4)

{
  int iVar1;
  undefined4 uVar2;
  longlong lVar3;
  undefined8 uVar4;
  char *pcVar5;
  undefined8 *puVar6;
  undefined1 auStack_88 [32];
  undefined4 local_68;
  undefined8 local_58;
  undefined8 *local_50;
  undefined8 *local_48;
  ulonglong local_40;

  local_58 = 0xfffffffffffffffe;
  local_40 = DAT_1403fff60 ^ (ulonglong)auStack_88;
  DAT_14040b42c = DAT_14040b42c - ((int)DAT_14040b428 + (int)DAT_14040b430);
  *(undefined1 *)(param_1 + 0x125) = 0;
  local_50 = param_2;
  local_48 = param_4;
  if ((undefined8 *)(param_1 + 0x100) != param_2) {
    FUN_140004d38((undefined8 *)(param_1 + 0x100),param_2,0);
  }
  DAT_14040b430 = DAT_14040b430 + 50247.1;
  *(undefined4 *)(param_1 + 0x120) = param_3;
  if ((undefined8 *)(param_1 + 0x130) != param_4) {
    FUN_140004d38((undefined8 *)(param_1 + 0x130),param_4,0);
  }
  if (*(longlong *)(param_1 + 0xe0) != 0) {
    FUN_14006fa9c();
    *(undefined8 *)(param_1 + 0xe0) = 0;
  }
  *(undefined4 *)(param_1 + 0xfc) = 0;
  local_68 = 0;
  lVar3 = FUN_14006f720(0,1,2);
  *(longlong *)(param_1 + 0xe0) = lVar3;
  if (lVar3 == 0) {
    pcVar5 = "An error occurred while trying to create an ENet client host.";
  }
  else {
    *(code **)(lVar3 + 0xaa8) = FUN_1400704d0;
    FUN_14006e704(*(undefined8 *)(param_1 + 0xe0));
    puVar6 = param_2;
    if (0xf < (ulonglong)param_2[3]) {
      puVar6 = (undefined8 *)*param_2;
    }
    FUN_1400748a4(param_1 + 0xa8,puVar6);
    *(short *)(param_1 + 0xbc) = (short)param_3;
    lVar3 = FUN_14006fb34(*(undefined8 *)(param_1 + 0xe0),param_1 + 0xa8,2);
    *(longlong *)(param_1 + 0xe8) = lVar3;
    if (lVar3 != 0) {
      FUN_140071910(*(undefined8 *)(param_1 + 0xe0));
      DAT_14040b42c = DAT_14040b42c - ((int)DAT_14040b428 + (int)DAT_14040b430);
      iVar1 = FUN_140008a88(0);
      *(int *)(param_1 + 0xf0) = iVar1 + 10000;
      uVar2 = FUN_140008a88(0);
      *(undefined4 *)(param_1 + 0xf4) = uVar2;
      lVar3 = FUN_1400a6e18();
      *(undefined4 *)(lVar3 + 0x13ac) = uVar2;
      *(undefined4 *)(param_1 + 0xf8) = 1;
      if (0xf < (ulonglong)param_2[3]) {
        FUN_140004184(*param_2,param_2[3] + 1,1);
      }
      param_2[3] = 0xf;
      param_2[2] = 0;
      if (0xf < (ulonglong)param_2[3]) {
        param_2 = (undefined8 *)*param_2;
      }
      *(undefined1 *)param_2 = 0;
      if (0xf < (ulonglong)param_4[3]) {
        FUN_140004184(*param_4,param_4[3] + 1,1);
      }
      param_4[3] = 0xf;
      param_4[2] = 0;
      if (0xf < (ulonglong)param_4[3]) {
        param_4 = (undefined8 *)*param_4;
      }
      uVar4 = 1;
      goto LAB_1401c5752;
    }
    pcVar5 = "No available peers for initiating an ENet connection.";
  }
  FUN_1400999a8(pcVar5);
  if (0xf < (ulonglong)param_2[3]) {
    FUN_140004184(*param_2,param_2[3] + 1,1);
  }
  param_2[3] = 0xf;
  param_2[2] = 0;
  *(undefined1 *)param_2 = 0;
  if (0xf < (ulonglong)param_4[3]) {
    FUN_140004184(*param_4,param_4[3] + 1,1);
  }
  param_4[3] = 0xf;
  param_4[2] = 0;
  if (0xf < (ulonglong)param_4[3]) {
    param_4 = (undefined8 *)*param_4;
  }
  uVar4 = 0;
LAB_1401c5752:
  *(undefined1 *)param_4 = 0;
  return uVar4;
}
