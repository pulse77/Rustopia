
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1401adad8(undefined8 param_1,longlong param_2)

{
  undefined8 uVar1;
  undefined8 *puVar2;
  undefined1 auStack_58 [32];
  undefined8 local_38;
  undefined1 local_30;
  undefined7 uStack_2f;
  undefined8 local_20;
  ulonglong local_18;
  ulonglong local_10;

  local_38 = 0xfffffffffffffffe;
  local_10 = DAT_1403fff60 ^ (ulonglong)auStack_58;
  DAT_14040b37c = DAT_14040b37c - ((int)DAT_14040b378 + (int)DAT_14040b380);
  FUN_1402c47f4();
  DAT_14040b37c = DAT_14040b37c - ((int)DAT_14040b378 + (int)DAT_14040b380);
  puVar2 = (undefined8 *)(param_2 + 0x20);
  if (0xf < *(ulonglong *)(param_2 + 0x38)) {
    puVar2 = (undefined8 *)*puVar2;
  }
  uVar1 = FUN_1400a6e70();
  FUN_1401a5abc(uVar1,0);
  uVar1 = FUN_1400a6e70();
  FUN_1401a97ac(uVar1);
  local_18 = 0xf;
  local_20 = 0;
  local_30 = 0;
  FUN_140004e60(&local_30,&DAT_14034a7e4,3);
  uVar1 = FUN_140008a50();
  uVar1 = FUN_14001dc6c(uVar1,&local_30);
  FUN_140230884(uVar1,puVar2);
  if (0xf < local_18) {
    FUN_140004184(CONCAT71(uStack_2f,local_30),local_18 + 1,1);
  }
  return;
}
