/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_140037c78(longlong param_1,longlong param_2)

{
  char cVar1;
  int iVar2;
  longlong lVar3;
  undefined8 uVar4;
  ulonglong uVar5;
  int *piVar6;
  ulonglong uVar7;
  undefined1 auStack_498 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_478;
  undefined4 local_470 [2];
  longlong local_468;
  undefined1 local_450;
  undefined8 local_440;
  undefined8 local_438;
  undefined8 local_430;
  undefined8 local_428;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_420;
  undefined7 uStack_41f;
  undefined8 local_410;
  ulonglong local_408;
  undefined1 local_400;
  undefined7 uStack_3ff;
  undefined8 local_3f0;
  ulonglong local_3e8;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_3e0;
  undefined7 uStack_3df;
  ulonglong local_3d0;
  ulonglong local_3c8;
  undefined1 local_3c0;
  undefined7 uStack_3bf;
  undefined8 local_3b0;
  ulonglong local_3a8;
  undefined1 local_398 [432];
  undefined1 local_1e8 [432];
  ulonglong local_38;
  
  local_428 = 0xfffffffffffffffe;
  local_38 = DAT_1403fff60 ^ (ulonglong)auStack_498;
  if (**(int **)(param_1 + 0x178) == 0) {
    return;
  }
  iVar2 = FUN_140066ddc(param_2);
  if (**(int **)(param_1 + 0x148) == 0) {
    if (iVar2 != 6) {
      return;
    }
    piVar6 = (int *)(param_2 + 0x90);
    if (*piVar6 == 0) {
      *piVar6 = 5;
      *(undefined4 *)(param_2 + 0xa0) = 0;
      if (*(longlong *)(param_2 + 0xd0) != 0) {
        FUN_14000b018(*(longlong *)(param_2 + 0xd0),piVar6);
      }
    }
    if (*(char *)(param_2 + 0xa0) != '\r') {
      return;
    }
    if (**(int **)(param_1 + 0x180) == 0) {
      return;
    }
    lVar3 = FUN_140090d70();
    if (lVar3 != 0) {
      return;
    }
    local_3c8 = 0xf;
    local_3d0 = 0;
    local_3e0 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(&local_3e0,"ActivateKeyboard",0x10);
    uVar4 = FUN_14006a564(param_1 + 0x48,&local_3e0);
    FUN_14000b160(uVar4,0);
    if (local_3c8 < 0x10) {
      return;
    }
    uVar4 = CONCAT71(uStack_3df,local_3e0);
    uVar5 = local_3c8;
  }
  else {
    if (iVar2 == 6) {
      piVar6 = (int *)(param_2 + 0x90);
      if (*piVar6 == 0) {
        *piVar6 = 5;
        *(undefined4 *)(param_2 + 0xa0) = 0;
        if (*(longlong *)(param_2 + 0xd0) != 0) {
          FUN_14000b018(*(longlong *)(param_2 + 0xd0),piVar6);
        }
      }
      if (0xff < *(uint *)(param_2 + 0xa0)) {
        return;
      }
      if (*piVar6 == 0) {
        *piVar6 = 5;
        *(undefined4 *)(param_2 + 0xa0) = 0;
        if (*(longlong *)(param_2 + 0xd0) != 0) {
          FUN_14000b018(*(longlong *)(param_2 + 0xd0),piVar6);
        }
      }
      cVar1 = *(char *)(param_2 + 0xa0);
      FUN_1400a030c(&local_3e0);
      if (cVar1 == '\b') {
        if (local_3d0 != 0) {
          FUN_140004f60(&local_3e0,local_3d0 - 1,1);
        }
      }
      else if (cVar1 == '\r') {
        local_478 = &local_420;
        local_408 = 0xf;
        local_410 = 0;
        local_420 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
        FUN_140004d38(&local_420,&local_3e0,0,0xffffffffffffffff);
        uVar4 = FUN_140038b88();
        uVar4 = FUN_140087064(uVar4,&local_400,&local_420);
        FID_conflict_operator_(&local_3e0,uVar4);
        if (0xf < local_3e8) {
          FUN_140004184(CONCAT71(uStack_3ff,local_400),local_3e8 + 1,1);
        }
        local_408 = 0xf;
        local_410 = 0;
        local_420 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
        FUN_140004e60(&local_420,&DAT_1403288ac,4);
        uVar4 = FUN_14006a64c(param_1 + 0x48,&local_420);
        FUN_1400985f0(uVar4,&local_3e0);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_420);
        local_478 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_470;
        local_438 = 0xf;
        local_440 = 0;
        local_450 = 0;
        local_430 = 0;
        local_470[0] = 7;
        local_468 = param_1;
        FUN_14000a524(local_398,local_470);
        local_408 = 0xf;
        local_410 = 0;
        local_420 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
        FUN_140004e60(&local_420,"CloseKeyboard",0xd);
        uVar4 = FUN_14006a564(param_1 + 0x48,&local_420);
        FUN_14000b160(uVar4,local_398);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_420);
        _eh_vector_destructor_iterator_(local_398,0x48,6,FUN_1400983f0);
      }
      else if (local_3d0 < **(uint **)(param_1 + 0x150)) {
        FUN_140014bfc(&local_3e0,1,cVar1);
      }
      uVar4 = FUN_14008e540(&local_420,&local_3e0,**(int **)(param_1 + 0x170) == 0);
      FUN_1400a027c(uVar4);
      uVar4 = FUN_1400315fc(local_470,&local_3e0);
      FUN_14000a524(local_1e8,uVar4);
      local_408 = 0xf;
      local_410 = 0;
      local_420 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
      FUN_140004e60(&local_420,"OnInputChange",0xd);
      uVar4 = FUN_14006a564(param_1 + 0x48,&local_420);
      FUN_14000b160(uVar4,local_1e8);
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_420);
      _eh_vector_destructor_iterator_(local_1e8,0x48,6,FUN_1400983f0);
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_3e0);
      return;
    }
    if (iVar2 != 8) {
      return;
    }
    uVar7 = 0xf;
    local_410 = 0;
    local_420 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    local_408 = uVar7;
    FUN_140004d38(&local_420,param_2 + 0xb0,0,0xffffffffffffffff);
    local_3b0 = 0;
    local_3c0 = 0;
    local_3a8 = uVar7;
    FUN_140004d38(&local_3c0,*(undefined8 *)(param_1 + 0x110),0,0xffffffffffffffff);
    FUN_1400149a8(&local_3c0,&local_420,0,0xffffffffffffffff);
    FUN_14008e400(&local_3c0,**(undefined4 **)(param_1 + 0x150));
    uVar4 = FUN_14008e540(&local_400,&local_3c0,**(int **)(param_1 + 0x170) == 0);
    FID_conflict_operator_(&local_3c0,uVar4);
    if (0xf < local_3e8) {
      FUN_140004184(CONCAT71(uStack_3ff,local_400),local_3e8 + 1,1);
    }
    local_3f0 = 0;
    local_400 = 0;
    local_3e8 = uVar7;
    if (**(int **)(param_1 + 0x148) == 0) {
      FUN_140004e60(&local_400,&DAT_1403288a4,4);
      uVar4 = FUN_14006a64c(param_1 + 0x48,&local_400);
      FUN_1400985f0(uVar4,&local_3c0);
      if (0xf < local_3e8) {
        FUN_140004184(CONCAT71(uStack_3ff,local_400),local_3e8 + 1,1);
      }
    }
    else {
      FUN_140004d38(&local_400,&local_3c0,0,0xffffffffffffffff);
      FUN_1400a027c(&local_400);
    }
    if (0xf < local_3a8) {
      FUN_140004184(CONCAT71(uStack_3bf,local_3c0),local_3a8 + 1,1);
    }
    local_3b0 = 0;
    local_3c0 = 0;
    if (local_408 < 0x10) {
      return;
    }
    uVar4 = CONCAT71(uStack_41f,local_420);
    uVar5 = local_408;
    local_3a8 = uVar7;
  }
  FUN_140004184(uVar4,uVar5 + 1,1);
  return;
}
