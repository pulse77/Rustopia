
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1401c8860(longlong param_1,char param_2,undefined4 param_3)

{
  undefined4 uVar1;
  undefined8 uVar2;
  undefined8 uVar3;
  undefined1 auStack_78 [32];
  undefined8 local_58;
  undefined4 local_50;
  undefined8 local_48;
  undefined1 local_40;
  undefined7 uStack_3f;
  undefined8 local_30;
  ulonglong local_28;
  ulonglong local_20;
  
  local_48 = 0xfffffffffffffffe;
  local_20 = DAT_1403fff60 ^ (ulonglong)auStack_78;
  *(undefined4 *)(param_1 + 0x150) = 0;
  FUN_14020a070("Disconnected?! Will attempt to reconnect...");
  uVar2 = FUN_1400a6e70();
  FUN_1401aa060(uVar2);
  if (DAT_14040b430 < 159.656) {
    DAT_14040b42c = DAT_14040b42c - DAT_14040b428;
  }
  *(undefined1 *)(param_1 + 0x125) = 0;
  DAT_14040b42c = DAT_14040b42c - ((int)DAT_14040b428 + (int)DAT_14040b430);
  *(undefined1 *)(param_1 + 0x124) = 1;
  DAT_14040b430 = DAT_14040b430 + 56991.3;
  if (param_2 != '\0') {
    param_3 = 1;
  }
  local_28 = 0xf;
  local_30 = 0;
  local_40 = 0;
  FUN_140004e60(&local_40,"OnReconnect",0xb);
  uVar1 = FUN_1400068b8();
  uVar2 = FUN_1400a6e70();
  uVar3 = FUN_1400a2098();
  local_58 = 0;
  local_50 = uVar1;
  FUN_140067acc(uVar3,uVar2,param_3,&local_40);
  if (0xf < local_28) {
    FUN_140004184(CONCAT71(uStack_3f,local_40),local_28 + 1,1);
  }
  return;
}


