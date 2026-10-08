
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_14020f64c(longlong param_1)

{
  undefined4 uVar1;
  longlong lVar2;
  undefined8 uVar3;
  undefined1 auStack_88 [32];
  char *local_68;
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
  _DAT_14040b5ec = _DAT_14040b5ec + 1;
  if (param_1 == 0) {
    local_38 = 0xf;
    local_40 = 0;
    local_50 = 0;
    FUN_140004e60(&local_50,"OnlineMenu",10);
    lVar2 = FUN_1400a2050();
    lVar2 = FUN_14001dc6c(lVar2 + 0x908,&local_50);
    if (0xf < local_38) {
      FUN_140004184(CONCAT71(uStack_4f,local_50),local_38 + 1,1);
    }
    local_38 = 0xf;
    local_40 = 0;
    local_50 = 0;
  }
  else {
    lVar2 = *(longlong *)(param_1 + 0x118);
  }
  if (lVar2 == 0) {
    local_68 = "pOnlineMenu!=nullptr";
    FUN_140060e08("ERROR","OnlineMenuOnConnect",0x5a,&DAT_140358dc4);
  }
  else {
    FUN_1400239c8(lVar2,1);
    FUN_14020ee5c();
    FUN_140024664(lVar2,0,500,0);
    _DAT_14040b5ec = _DAT_14040b5ec + 1;
    local_18 = 0xf;
    local_20 = 0;
    local_30 = 0;
    FUN_140004e60(&local_30,"OnDelete",8);
    uVar1 = FUN_1400068b8();
    uVar3 = FUN_1400a2098();
    local_68 = (char *)0x0;
    local_60 = uVar1;
    FUN_14006791c(uVar3,lVar2,500,&local_30);
    if (0xf < local_18) {
      FUN_140004184(CONCAT71(uStack_2f,local_30),local_18 + 1,1);
    }
    lVar2 = FUN_1400a6e18();
    *(undefined1 *)(*(longlong *)(lVar2 + 0x1010) + 0x124) = 0;
    FUN_1402c3c54();
  }
  return;
}
