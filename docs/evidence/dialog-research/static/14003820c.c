/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_14003820c(longlong param_1)

{
  undefined8 uVar1;
  undefined1 *puVar2;
  undefined1 auStack_288 [32];
  undefined8 local_268;
  undefined4 *local_260;
  undefined4 local_258 [2];
  longlong local_250;
  undefined1 local_238;
  undefined8 local_228;
  undefined8 local_220;
  undefined8 local_218;
  undefined1 local_210;
  undefined7 uStack_20f;
  undefined8 local_200;
  ulonglong local_1f8;
  undefined1 local_1f0;
  undefined7 uStack_1ef;
  undefined8 local_1e0;
  ulonglong local_1d8;
  undefined1 local_1c8 [432];
  ulonglong local_18;
  
  local_268 = 0xfffffffffffffffe;
  local_18 = DAT_1403fff60 ^ (ulonglong)auStack_288;
  local_1f8 = 0xf;
  local_200 = 0;
  local_210 = 0;
  FUN_140004e60(&local_210,"Unknown",7);
  if (*(longlong *)(param_1 + 0x40) != 0) {
    uVar1 = FUN_140020554(*(longlong *)(param_1 + 0x40),&local_1f0);
    FID_conflict_operator_(&local_210,uVar1);
    if (0xf < local_1d8) {
      FUN_140004184(CONCAT71(uStack_1ef,local_1f0),local_1d8 + 1,1);
    }
  }
  puVar2 = &local_210;
  if (0xf < local_1f8) {
    puVar2 = (undefined1 *)CONCAT71(uStack_20f,local_210);
  }
  FUN_1400999a8("Item %s losing focus, closing keyboard",puVar2);
  local_260 = local_258;
  local_220 = 0xf;
  local_228 = 0;
  local_238 = 0;
  local_218 = 0;
  local_258[0] = 7;
  local_250 = param_1;
  FUN_14000a524(local_1c8,local_258);
  local_1d8 = 0xf;
  local_1e0 = 0;
  local_1f0 = 0;
  FUN_140004e60(&local_1f0,"CloseKeyboard",0xd);
  uVar1 = FUN_14006a564(param_1 + 0x48,&local_1f0);
  FUN_14000b160(uVar1,local_1c8);
  if (0xf < local_1d8) {
    FUN_140004184(CONCAT71(uStack_1ef,local_1f0),local_1d8 + 1,1);
  }
  _eh_vector_destructor_iterator_(local_1c8,0x48,6,FUN_1400983f0);
  if (0xf < local_1f8) {
    FUN_140004184(CONCAT71(uStack_20f,local_210),local_1f8 + 1,1);
  }
  return;
}
