/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_140037230(longlong param_1)

{
  int iVar1;
  char cVar2;
  longlong lVar3;
  undefined8 uVar4;
  undefined4 *puVar5;
  longlong lVar6;
  ulonglong uVar7;
  undefined1 auStackY_2e8 [32];
  undefined1 local_2a8;
  undefined7 uStack_2a7;
  undefined8 local_298;
  ulonglong local_290;
  undefined1 local_288;
  undefined7 uStack_287;
  undefined8 local_278;
  ulonglong local_270;
  undefined4 local_268;
  undefined4 local_264;
  undefined4 local_260;
  undefined4 local_25c;
  undefined4 local_258;
  undefined4 local_254;
  undefined4 local_250;
  undefined1 local_248 [16];
  undefined8 local_238;
  undefined8 local_230;
  undefined4 local_228;
  undefined1 local_220;
  undefined8 local_210;
  undefined8 local_208;
  undefined1 local_200;
  undefined8 local_1f0;
  undefined8 local_1e8;
  undefined4 local_1d8 [4];
  undefined4 local_1c8;
  longlong local_198;
  ulonglong local_28;
  
  local_28 = DAT_1403fff60 ^ (ulonglong)auStackY_2e8;
  cVar2 = FUN_140090c98();
  if (cVar2 == '\0') {
    local_270 = 0xf;
    local_278 = 0;
    local_288 = 0;
    FUN_140004e60(&local_288,"Unknown",7);
    if (*(longlong *)(param_1 + 0x40) != 0) {
      uVar4 = FUN_140020554(*(longlong *)(param_1 + 0x40),&local_2a8);
      FID_conflict_operator_(&local_288,uVar4);
      if (0xf < local_290) {
        FUN_140004184(CONCAT71(uStack_2a7,local_2a8),local_290 + 1,1);
      }
    }
    local_230 = 0xf;
    local_238 = 0;
    local_248[0] = 0;
    local_208 = 0xf;
    local_210 = 0;
    local_220 = 0;
    local_1e8 = 0xf;
    local_1f0 = 0;
    local_200 = 0;
    local_268 = 1;
    if (local_248 != *(undefined1 **)(param_1 + 0x110)) {
      FUN_140004d38(local_248,*(undefined1 **)(param_1 + 0x110),0,0xffffffffffffffff);
    }
    local_290 = 0xf;
    local_298 = 0;
    local_2a8 = 0;
    FUN_140004d38(&local_2a8,*(undefined8 *)(param_1 + 0x110),0,0xffffffffffffffff);
    FUN_1400a027c(&local_2a8);
    local_260 = 0xc47a0000;
    local_25c = 0xc47a0000;
    local_264 = **(undefined4 **)(param_1 + 0x150);
    local_250 = 0x41f00000;
    local_258 = 0x43590000;
    local_254 = 0x42200000;
    iVar1 = **(int **)(param_1 + 0x168);
    if (iVar1 == 0) {
      local_228 = 0;
    }
    else if (iVar1 == 1) {
      local_228 = 1;
    }
    else if (iVar1 == 2) {
      local_228 = 2;
    }
    else if (iVar1 == 3) {
      local_228 = 3;
    }
    else if (iVar1 == 4) {
      local_228 = 4;
    }
    uVar4 = FUN_1400a2050();
    FUN_140008280(uVar4,&local_268);
    local_290 = 0xf;
    local_298 = 0;
    local_2a8 = 0;
    FUN_140004e60(&local_2a8,"hasFocus",8);
    puVar5 = (undefined4 *)FUN_14006a64c(param_1 + 0x48,&local_2a8);
    *puVar5 = 5;
    puVar5[4] = 1;
    if (*(longlong *)(puVar5 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(puVar5 + 0x10),puVar5);
    }
    if (0xf < local_290) {
      FUN_140004184(CONCAT71(uStack_2a7,local_2a8),local_290 + 1,1);
    }
    FUN_140090ca8(1);
    FUN_140090d80(*(undefined8 *)(param_1 + 0x40),1);
    _eh_vector_constructor_iterator_
              (local_1d8,0x48,6,(_func_void_void_ptr *)&LAB_14000a508,FUN_1400983f0);
    local_1d8[0] = 1;
    local_1c8 = 0x42280000;
    if (local_198 != 0) {
      FUN_14000b018(local_198,local_1d8);
    }
    lVar6 = FUN_1400a2050();
    FUN_14000b160(lVar6 + 0x210,local_1d8);
    _eh_vector_destructor_iterator_(local_1d8,0x48,6,FUN_1400983f0);
    FUN_140004a60(&local_268);
    if (local_270 < 0x10) {
      return;
    }
    uVar4 = CONCAT71(uStack_287,local_288);
    uVar7 = local_270;
  }
  else {
    lVar6 = *(longlong *)(param_1 + 0x40);
    lVar3 = FUN_140090d70();
    if (lVar3 == lVar6) {
      return;
    }
    FUN_140090ca8(0);
    local_290 = 0xf;
    local_298 = 0;
    local_2a8 = 0;
    FUN_140004e60(&local_2a8,"ActivateKeyboard",0x10);
    FUN_1400068b8();
    uVar4 = FUN_1400a2098();
    FUN_140067acc(uVar4,param_1,1,&local_2a8);
    if (local_290 < 0x10) {
      return;
    }
    uVar4 = CONCAT71(uStack_2a7,local_2a8);
    uVar7 = local_290;
  }
  FUN_140004184(uVar4,uVar7 + 1,1);
  return;
}
