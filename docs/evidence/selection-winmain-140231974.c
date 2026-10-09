
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_140231974(undefined8 *param_1)

{
  longlong lVar1;
  undefined8 uVar2;
  undefined8 uVar3;
  undefined1 auStack_b8 [40];
  undefined8 local_90;
  undefined8 *local_88;
  undefined1 local_80;
  undefined7 uStack_7f;
  undefined8 local_70;
  ulonglong local_68;
  undefined1 local_60;
  undefined7 uStack_5f;
  undefined8 local_50;
  ulonglong local_48;
  undefined1 local_40;
  undefined7 uStack_3f;
  undefined8 local_30;
  ulonglong local_28;
  ulonglong local_20;

  local_90 = 0xfffffffffffffffe;
  local_20 = DAT_1403fff60 ^ (ulonglong)auStack_b8;
  DAT_14040b6a8 = DAT_14040b6a8 + 136929.0;
  local_88 = param_1;
  lVar1 = FUN_1400a6e70();
  lVar1 = FUN_140289fb4(lVar1 + 0x1b0,0x12);
  if (lVar1 != 0) {
    uVar2 = FUN_1400a6e70();
    FUN_1401a9860(uVar2,0x12);
    lVar1 = FUN_1400a6e70();
    FUN_14028a300(lVar1 + 0x1b0,0,0x12);
  }
  local_28 = 0xf;
  local_30 = 0;
  local_40 = 0;
  FUN_140004e60(&local_40,"lastworld",9);
  local_48 = 0xf;
  local_50 = 0;
  local_60 = 0;
  FUN_140004d38(&local_60,param_1,0,0xffffffffffffffff);
  uVar2 = FUN_14020e950(&local_80,&local_60);
  uVar3 = FUN_1400a6e18();
  uVar3 = FUN_1400a4594(uVar3,&local_40);
  FUN_1400985f0(uVar3,uVar2);
  if (0xf < local_68) {
    FUN_140004184(CONCAT71(uStack_7f,local_80),local_68 + 1,1);
  }
  local_68 = 0xf;
  local_70 = 0;
  local_80 = 0;
  if (0xf < local_28) {
    FUN_140004184(CONCAT71(uStack_3f,local_40),local_28 + 1,1);
  }
  DAT_14040b6a8 = DAT_14040b6a8 + 133117.0;
  uVar2 = FUN_14001fda8(&local_60,"action|join_request\nname|",param_1);
  uVar2 = FUN_1400313b0(&local_80,uVar2,&DAT_14035eb4c);
  lVar1 = FUN_1400a6e18();
  FUN_14028503c(3,uVar2,*(undefined8 *)(*(longlong *)(lVar1 + 0x1010) + 0xe8));
  if (0xf < local_68) {
    FUN_140004184(CONCAT71(uStack_7f,local_80),local_68 + 1,1);
  }
  local_68 = 0xf;
  local_70 = 0;
  local_80 = 0;
  if (0xf < local_48) {
    FUN_140004184(CONCAT71(uStack_5f,local_60),local_48 + 1,1);
  }
  local_68 = 0xf;
  local_70 = 0;
  local_80 = 0;
  FUN_140004e60(&local_80,"Entering world",0xe);
  FUN_14020aec4(&local_80);
  if (0xf < (ulonglong)param_1[3]) {
    FUN_140004184(*param_1,param_1[3] + 1,1);
  }
  param_1[3] = 0xf;
  param_1[2] = 0;
  if (0xf < (ulonglong)param_1[3]) {
    param_1 = (undefined8 *)*param_1;
  }
  *(undefined1 *)param_1 = 0;
  return;
}
