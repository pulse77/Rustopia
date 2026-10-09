
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1402317fc(void)

{
  undefined4 uVar1;
  undefined8 uVar2;
  longlong lVar3;
  undefined1 auStack_88 [32];
  undefined4 local_68;
  undefined4 local_60;
  undefined8 local_58;
  undefined1 local_50;
  undefined7 uStack_4f;
  undefined8 local_40;
  ulonglong local_38;
  undefined1 local_30;
  undefined7 uStack_2f;
  undefined8 local_20;
  ulonglong local_18;
  ulonglong local_10;

  local_58 = 0xfffffffffffffffe;
  local_10 = DAT_1403fff60 ^ (ulonglong)auStack_88;
  local_38 = 0xf;
  local_40 = 0;
  local_50 = 0;
  FUN_140004e60(&local_50,"WorldSelectMenu",0xf);
  uVar2 = FUN_140008a50();
  lVar3 = FUN_14001dc6c(uVar2,&local_50);
  if (0xf < local_38) {
    FUN_140004184(CONCAT71(uStack_4f,local_50),local_38 + 1,1);
  }
  local_38 = 0xf;
  local_40 = 0;
  local_50 = 0;
  DAT_14040b6a8 = DAT_14040b6a8 + 132611.0;
  if (lVar3 != 0) {
    local_18 = 0xf;
    local_20 = 0;
    local_30 = 0;
    FUN_140004e60(&local_30,"Start",5);
    uVar2 = FUN_14001dc6c(lVar3,&local_30);
    if (0xf < local_18) {
      FUN_140004184(CONCAT71(uStack_2f,local_30),local_18 + 1,1);
    }
    local_18 = 0xf;
    local_20 = 0;
    local_30 = 0;
    local_60 = FUN_1400068b8();
    local_68 = 0x3f800000;
    FUN_140025f74(uVar2,1,300,0);
    FUN_14020b35c();
    uVar1 = FUN_1400068b8();
    FUN_140023d4c(uVar2,1,0,uVar1);
  }
  return;
}
