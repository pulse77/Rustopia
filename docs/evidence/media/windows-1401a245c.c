
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_1401a245c(longlong param_1,
                  basic_string<char,std::char_traits<char>,std::allocator<char>_> *param_2,
                  basic_string<char,std::char_traits<char>,std::allocator<char>_> *param_3,
                  basic_string<char,std::char_traits<char>,std::allocator<char>_> *param_4)

{
  ulonglong uVar1;
  int iVar2;
  undefined8 uVar3;
  longlong lVar4;
  longlong lVar5;
  undefined8 *puVar6;
  undefined8 uVar7;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *pbVar8;
  size_t _Size;
  undefined1 auStackY_318 [32];
  undefined8 *local_2e8;
  undefined8 local_2e0;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_2d8;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_2d0;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_2c8;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_2c0;
  undefined7 uStack_2bf;
  undefined8 local_2b0;
  ulonglong local_2a8;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_2a0;
  undefined8 uStack_298;
  longlong local_290;
  ulonglong local_288;
  undefined8 local_280 [3];
  ulonglong local_268;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_260;
  undefined7 uStack_25f;
  ulonglong local_250;
  ulonglong local_248;
  undefined1 local_240 [56];
  undefined1 local_208 [72];
  undefined4 local_1c0 [4];
  undefined4 local_1b0;
  longlong local_180;
  undefined1 local_178 [288];
  ulonglong local_58;

  local_2e0 = 0xfffffffffffffffe;
  local_58 = DAT_1403fff60 ^ (ulonglong)auStackY_318;
  _DAT_14040b364 = _DAT_14040b364 + 0x15;
  local_288 = 0xf;
  uVar3 = 0;
  local_290 = 0;
  local_2a0 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
              ((ulonglong)local_2a0 & 0xffffffffffffff00);
  local_2d8 = param_2;
  local_2d0 = param_3;
  local_2c8 = param_4;
  FUN_140004e60(&local_2a0,&DAT_14034a05c,4);
  FUN_14001e5dc(*(undefined8 *)(param_1 + 0x40),&local_2a0);
  if (0xf < local_288) {
    FUN_140004184(local_2a0,local_288 + 1,1);
  }
  local_2e8 = operator_new(0x288);
  if (local_2e8 != (undefined8 *)0x0) {
    uVar3 = FUN_14003424c(local_2e8);
  }
  lVar4 = FUN_14001e3b0(*(undefined8 *)(param_1 + 0x40),uVar3);
  uVar3 = FUN_1400936a0(&local_2c0,param_4);
  FID_conflict_operator_(param_4,uVar3);
  if (0xf < local_2a8) {
    FUN_140004184(CONCAT71(uStack_2bf,local_2c0),local_2a8 + 1,1);
  }
  local_288 = 0xf;
  local_290 = 0;
  local_2a0 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
              ((ulonglong)local_2a0 & 0xffffffffffffff00);
  FUN_140004e60(&local_2a0,"tankid_name",0xb);
  uVar3 = FUN_1400a6e18();
  lVar5 = FUN_1400a4594(uVar3,&local_2a0);
  if (0xf < local_288) {
    FUN_140004184(local_2a0,local_288 + 1,1);
  }
  local_288 = 0xf;
  local_290 = 0;
  local_2a0 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
              ((ulonglong)local_2a0 & 0xffffffffffffff00);
  DAT_14040b368 = DAT_14040b368 + 93044.9;
  local_248 = 0xf;
  local_250 = 0;
  local_260 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004d38(&local_260,lVar5 + 0x20,0,0xffffffffffffffff);
  uVar1 = local_250;
  pbVar8 = &local_260;
  if (0xf < local_248) {
    pbVar8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
             CONCAT71(uStack_25f,local_260);
  }
  _Size = 6;
  if (local_250 < 6) {
    _Size = local_250;
  }
  if (((_Size == 0) || (iVar2 = memcmp(pbVar8,"Ubidev",_Size), iVar2 == 0)) && (uVar1 == 6)) {
    uVar3 = FUN_140031458(&local_2c0,param_3,&DAT_14034a01c);
    puVar6 = (undefined8 *)FUN_140056bb0(&local_2a0,uVar3,param_4);
    pbVar8 = param_2;
    if (0xf < *(ulonglong *)(param_2 + 0x18)) {
      pbVar8 = *(basic_string<char,std::char_traits<char>,std::allocator<char>_> **)param_2;
    }
    if (0xf < (ulonglong)puVar6[3]) {
      puVar6 = (undefined8 *)*puVar6;
    }
    FUN_14020a070("Starting download of %s to %s",puVar6,pbVar8);
    if (0xf < local_288) {
      FUN_140004184(local_2a0,local_288 + 1,1);
    }
    local_288 = 0xf;
    local_290 = 0;
    local_2a0 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                ((ulonglong)local_2a0 & 0xffffffffffffff00);
    if (0xf < local_2a8) {
      FUN_140004184(CONCAT71(uStack_2bf,local_2c0),local_2a8 + 1,1);
    }
  }
  uVar3 = FUN_1400936a0(&local_2c0,param_2);
  FID_conflict_operator_(param_2,uVar3);
  if (0xf < local_2a8) {
    FUN_140004184(CONCAT71(uStack_2bf,local_2c0),local_2a8 + 1,1);
  }
  local_2e8 = local_280;
  uVar3 = FUN_14001fda8(&local_2c0,"cache/",param_2);
  uVar3 = FUN_14008dfbc(local_280,uVar3);
  uVar7 = FUN_14009fd98(&local_2a0);
  FUN_1400a064c(uVar7,uVar3);
  if (0xf < local_2a8) {
    FUN_140004184(CONCAT71(uStack_2bf,local_2c0),local_2a8 + 1,1);
  }
  _eh_vector_constructor_iterator_
            (local_208,0x48,6,(_func_void_void_ptr *)&LAB_14000a508,FUN_1400983f0);
  local_2a0 = &local_2c0;
  local_2a8 = 0xf;
  local_2b0 = 0;
  local_2c0 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004d38(&local_2c0,param_2,0,0xffffffffffffffff);
  uVar3 = FUN_1400a6e18();
  uVar3 = FUN_1400a5a88(uVar3,local_280,&local_2c0);
  FUN_1400985f0(local_208,uVar3);
  if (0xf < local_268) {
    FUN_140004184(local_280[0],local_268 + 1,1);
  }
  _DAT_14040b364 = _DAT_14040b364 + 0x18;
  local_2a8 = 0xf;
  local_2b0 = 0;
  local_2c0 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(&local_2c0,"SetFileOutput",0xd);
  lVar4 = lVar4 + 0x48;
  uVar3 = FUN_14006a564(lVar4,&local_2c0);
  FUN_14000b160(uVar3,local_208);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_2c0);
  iVar2 = FUN_1402d3d58();
  if (iVar2 % 100 == 0x4c) {
    DAT_14040b368 = DAT_14040b368 + (float)(int)DAT_14040b360;
  }
  FUN_1401a2e34(local_208);
  DAT_14040b368 = DAT_14040b368 + 3112.43;
  FUN_1400985f0(local_208,param_3);
  local_1c0[0] = 5;
  local_1b0 = 0x50;
  if (local_180 != 0) {
    FUN_14000b018(local_180,local_1c0);
  }
  FUN_1400985f0(local_178,param_4);
  local_2a8 = 0xf;
  local_2b0 = 0;
  local_2c0 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(&local_2c0,&DAT_14034a0a8,4);
  uVar3 = FUN_14006a564(lVar4,&local_2c0);
  FUN_14000b160(uVar3,local_208);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_2c0);
  uStack_298._0_4_ = 0;
  local_2a0 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)&LAB_1400452ac;
  local_290 = param_1;
  FUN_1401a2cfc(local_240,&local_2a0);
  local_2e8._0_4_ = 1;
  local_2a8 = 0xf;
  local_2b0 = 0;
  local_2c0 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(&local_2c0,"OnError",7);
  uVar3 = FUN_14006a564(lVar4,&local_2c0);
  FUN_1400152b4(uVar3,local_280,&local_2e8,local_240);
  FUN_140082dac(local_280);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_2c0);
  FUN_140012d98(local_240);
  uStack_298._0_4_ = 0;
  local_2a0 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)&LAB_1401a2dec;
  local_290 = param_1;
  FUN_1401a2cfc(local_240,&local_2a0);
  local_2e8._0_4_ = 1;
  local_2a8 = 0xf;
  local_2b0 = 0;
  local_2c0 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(&local_2c0,"OnFinish",8);
  uVar3 = FUN_14006a564(lVar4,&local_2c0);
  FUN_1400152b4(uVar3,local_280,&local_2e8,local_240);
  FUN_140082dac(local_280);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_2c0);
  FUN_140012d98(local_240);
  iVar2 = FUN_1402d3d58();
  if (iVar2 % 100 == 0x36) {
    DAT_14040b368 = DAT_14040b368 + (float)(int)DAT_14040b360;
  }
  uStack_298 = (ulonglong)uStack_298._4_4_ << 0x20;
  local_2a0 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)FUN_1401a2ca8;
  local_290 = param_1;
  FUN_1401a2cfc(local_240);
  local_2e8 = (undefined8 *)CONCAT44(local_2e8._4_4_,1);
  local_2b0 = 0;
  local_2a8 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(&local_2c0,false,0);
  FUN_140004e60(&local_2c0,"OnStatusUpdate",0xe);
  uVar3 = FUN_14006a564(lVar4,&local_2c0);
  FUN_1400152b4(uVar3,local_280,&local_2e8,local_240);
  FUN_140082dac(local_280);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_2c0);
  FUN_140012d98(local_240);
  _eh_vector_destructor_iterator_(local_208,0x48,6,FUN_1400983f0);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_260);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(param_2);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(param_3);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(param_4);
  return;
}
