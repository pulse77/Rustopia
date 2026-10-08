
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_1402c5d04(int *param_1)

{
  int iVar1;
  int iVar2;
  int iVar3;
  int iVar4;
  char *pcVar5;
  undefined8 uVar6;
  undefined8 uVar7;
  longlong lVar8;
  undefined8 ***pppuVar9;
  int *piVar10;
  undefined1 auStack_208 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_1e8;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_1d8;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_1d0;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_1c8 [16];
  undefined8 local_1b8;
  undefined8 local_1b0;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_1a8 [16];
  undefined8 local_198;
  undefined8 local_190;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_188 [16];
  undefined8 local_178;
  undefined8 local_170;
  undefined1 local_168 [16];
  undefined8 local_158;
  undefined8 local_150;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_148;
  undefined1 local_140 [32];
  undefined8 local_120;
  undefined8 local_118 [2];
  undefined8 local_108;
  ulonglong local_100;
  undefined8 **local_f8 [3];
  ulonglong local_e0;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_d8 [32];
  undefined8 **local_b8 [2];
  longlong local_a8;
  ulonglong local_a0;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_98 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_78 [16];
  undefined8 local_68;
  undefined8 local_60;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_58 [32];
  ulonglong local_38;

  local_120 = 0xfffffffffffffffe;
  local_38 = DAT_1403fff60 ^ (ulonglong)auStack_208;
  if (*param_1 == 0) {
    *param_1 = 6;
    param_1[2] = 0;
    param_1[3] = 0;
    if (*(longlong *)(param_1 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(param_1 + 0x10),param_1);
    }
  }
  piVar10 = param_1 + 0x1a;
  if (0xf < *(ulonglong *)(param_1 + 0x20)) {
    piVar10 = *(int **)piVar10;
  }
  FUN_140094c5c(local_140,piVar10);
  DAT_14050bea8 = DAT_14050bea8 + 3.0;
  local_60 = 0xf;
  local_68 = 0;
  local_78[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  local_1d0 = local_1c8;
  local_1b0 = 0xf;
  local_1b8 = 0;
  local_1c8[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(local_1c8,&DAT_14036f964,1);
  local_190 = 0xf;
  local_198 = 0;
  local_1a8[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(local_1a8,"server",6);
  local_1e8 = local_1c8;
  FUN_140094fe0(local_140,local_f8,local_1a8,1);
  local_1d8 = local_188;
  local_170 = 0xf;
  local_178 = 0;
  local_188[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(local_188,&DAT_14036f9cc,1);
  local_150 = 0xf;
  local_158 = 0;
  local_168[0] = 0;
  FUN_140004e60(local_168,&DAT_14036fc80,4);
  local_1e8 = local_188;
  pcVar5 = (char *)FUN_140094fe0(local_140,local_118,local_168,1);
  if (0xf < *(ulonglong *)(pcVar5 + 0x18)) {
    pcVar5 = *(char **)pcVar5;
  }
  iVar1 = FID_conflict_atoi(pcVar5);
  if (0xf < local_100) {
    FUN_140004184(local_118[0],local_100 + 1,1);
  }
  local_1d8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_168;
  local_150 = 0xf;
  local_158 = 0;
  local_168[0] = 0;
  FUN_140004e60(local_168,&DAT_14036fa24,1);
  local_170 = 0xf;
  local_178 = 0;
  local_188[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(local_188,"maint",5);
  local_1e8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_168;
  FUN_140094fe0(local_140,local_b8,local_188,1);
  local_1d8 = local_1a8;
  local_190 = 0xf;
  local_198 = 0;
  local_1a8[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(local_1a8,&DAT_14036fa4c,1);
  local_1b0 = 0xf;
  local_1b8 = 0;
  local_1c8[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(local_1c8,&DAT_14036fc88,4);
  local_1e8 = local_1a8;
  pcVar5 = (char *)FUN_140094fe0(local_140,local_118,local_1c8,1);
  if (0xf < *(ulonglong *)(pcVar5 + 0x18)) {
    pcVar5 = *(char **)pcVar5;
  }
  iVar2 = FID_conflict_atoi(pcVar5);
  if (0xf < local_100) {
    FUN_140004184(local_118[0],local_100 + 1,1);
  }
  local_1d8 = local_1a8;
  local_190 = 0xf;
  local_198 = 0;
  local_1a8[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(local_1a8,&DAT_14036fa6c,1);
  local_1b0 = 0xf;
  local_1b8 = 0;
  local_1c8[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(local_1c8,"beta_server",0xb);
  local_1e8 = local_1a8;
  FUN_140094fe0(local_140,local_98,local_1c8,1);
  local_1d8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_168;
  local_150 = 0xf;
  local_158 = 0;
  local_168[0] = 0;
  FUN_140004e60(local_168,&DAT_14036fa7c,1);
  local_170 = 0xf;
  local_178 = 0;
  local_188[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(local_188,"beta_port",9);
  local_1e8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_168;
  pcVar5 = (char *)FUN_140094fe0(local_140,local_118,local_188,1);
  if (0xf < *(ulonglong *)(pcVar5 + 0x18)) {
    pcVar5 = *(char **)pcVar5;
  }
  iVar3 = FID_conflict_atoi(pcVar5);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_118);
  local_1d8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_168;
  local_150 = 0xf;
  local_158 = 0;
  local_168[0] = 0;
  FUN_140004e60(local_168);
  local_178 = 0;
  local_170 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_188,false,0);
  FUN_140004e60(local_188,"beta_maint",10);
  local_1e8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_168;
  FUN_140094fe0(local_140,local_58,local_188,1);
  local_1d8 = local_1a8;
  local_198 = 0;
  local_190 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_1a8,false,0);
  FUN_140004e60(local_1a8);
  local_1b8 = 0;
  local_1b0 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_1c8,false,0);
  FUN_140004e60(local_1c8,"beta_type",9);
  local_1e8 = local_1a8;
  pcVar5 = (char *)FUN_140094fe0(local_140,local_118,local_1c8,1);
  if (0xf < *(ulonglong *)(pcVar5 + 0x18)) {
    pcVar5 = *(char **)pcVar5;
  }
  iVar4 = FID_conflict_atoi(pcVar5);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_118);
  DAT_14050bea8 = DAT_14050bea8 + 7.0;
  local_1d8 = local_d8;
  local_1d0 = local_1a8;
  local_148 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_118;
  local_198 = 0;
  local_190 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_1a8,false,0);
  FUN_140004e60(local_1a8);
  local_1b8 = 0;
  local_1b0 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_1c8,false,0);
  FUN_140004e60(local_1c8,&DAT_14036fccc,4);
  local_1e8 = local_1a8;
  uVar6 = FUN_140094fe0(local_140,local_d8,local_1c8,1);
  local_108 = 0;
  local_100 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_118,false,0);
  FUN_140004e60(local_118,&DAT_14036fcd4,4);
  uVar7 = FUN_1400a6e18();
  FUN_1400a48c4(uVar7,local_118,uVar6);
  uVar6 = FUN_1400a6e18();
  lVar8 = FUN_1402c68dc(uVar6,local_d8);
  lVar8 = *(longlong *)(lVar8 + 0x10);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_d8);
  if (lVar8 != 0) {
    uVar6 = FUN_1400a6e18();
    uVar6 = FUN_1402c68dc(uVar6,local_d8);
    FID_conflict_operator_(local_f8,uVar6);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_d8);
    uVar6 = FUN_1400a6e18();
    uVar6 = FUN_1402c68dc(uVar6,local_d8);
    FID_conflict_operator_(local_98,uVar6);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_d8);
    _DAT_14050bea4 = _DAT_14050bea4 + 1;
    lVar8 = FUN_1400a6e18();
    if (*(int *)(lVar8 + 0x1140) != 0) {
      lVar8 = FUN_1400a6e18();
      iVar1 = *(int *)(lVar8 + 0x1140);
    }
  }
  lVar8 = FUN_1400a6e18();
  if (*(char *)(lVar8 + 0x1330) != '\0') {
    lVar8 = FUN_1400a6e18();
    if (*(char *)(lVar8 + 0x1018) == '\0') {
      FUN_140004d38(local_f8,local_98,0,0xffffffffffffffff);
      FUN_140004d38(local_b8,local_58,0,0xffffffffffffffff);
      DAT_14050bea8 = DAT_14050bea8 + 26848.4;
      iVar1 = iVar3;
      iVar2 = iVar4;
    }
  }
  lVar8 = FUN_1400a6e18();
  *(undefined4 *)(*(longlong *)(lVar8 + 0x1010) + 0x150) = 0;
  lVar8 = FUN_1400a6e18();
  *(int *)(lVar8 + 0x132c) = iVar2;
  if (local_a8 == 0) {
    lVar8 = FUN_1400a6e18();
    if (*(char *)(lVar8 + 0x1330) == '\0') {
      DAT_14050bea8 = DAT_14050bea8 + 163972.0;
      pppuVar9 = local_f8;
      if (0xf < local_e0) {
        pppuVar9 = (undefined8 ***)local_f8[0];
      }
      FUN_14020a070("Located `wserver``, connecting...``",pppuVar9);
    }
    else {
      _DAT_14050bea4 = _DAT_14050bea4 + 1;
      pppuVar9 = local_f8;
      if (0xf < local_e0) {
        pppuVar9 = (undefined8 ***)local_f8[0];
      }
      FUN_14020a070("Located `5beta server``, connecting...``",pppuVar9);
      DAT_14050bea8 = DAT_14050bea8 + 164140.0;
    }
    local_148 = local_d8;
    local_1d8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_118;
    uVar6 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
            basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_d8,"");
    local_108 = 0;
    local_100 = 0;
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
              ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_118,false,0)
    ;
    FUN_140004d38(local_118,local_f8,0,0xffffffffffffffff);
    uVar7 = FUN_1400a6e88();
    FUN_1401c54c4(uVar7,local_118,iVar1,uVar6);
  }
  else {
    pppuVar9 = local_b8;
    if (0xf < local_a0) {
      pppuVar9 = (undefined8 ***)local_b8[0];
    }
    FUN_14020a070(pppuVar9);
    DAT_14050bea8 = DAT_14050bea8 + 3.0;
  }
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_58);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_98);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_b8);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_f8);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_78);
  FUN_140094d14(local_140);
  return;
}
