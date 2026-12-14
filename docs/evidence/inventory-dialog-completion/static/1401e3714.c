
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1401e3714(basic_string<char,std::char_traits<char>,std::allocator<char>_> *param_1,
                  undefined8 *param_2,
                  basic_string<char,std::char_traits<char>,std::allocator<char>_> *param_3)

{
  char cVar1;
  int iVar2;
  longlong lVar3;
  undefined8 uVar4;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *_Buf1;
  size_t _Size;
  undefined1 auStack_168 [32];
  undefined1 local_148 [8];
  undefined8 ***local_140 [2];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_130;
  undefined8 local_128;
  undefined8 *local_120;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_118;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_110;
  undefined8 ***local_108 [2];
  undefined8 local_f8;
  ulonglong local_f0;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_e8 [16];
  undefined8 local_d8;
  undefined8 local_d0;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_c8;
  undefined7 uStack_c7;
  undefined8 local_b8;
  ulonglong local_b0;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_a8 [16];
  undefined8 local_98;
  undefined8 local_90;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_88;
  undefined7 uStack_87;
  undefined8 local_78;
  ulonglong local_70;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_68 [32];
  ulonglong local_48;

  local_128 = 0xfffffffffffffffe;
  local_48 = DAT_1403fff60 ^ (ulonglong)auStack_168;
  _Buf1 = param_1;
  if (0xf < *(ulonglong *)(param_1 + 0x18)) {
    _Buf1 = *(basic_string<char,std::char_traits<char>,std::allocator<char>_> **)param_1;
  }
  _Size = 0xb;
  if (*(ulonglong *)(param_1 + 0x10) < 0xb) {
    _Size = *(size_t *)(param_1 + 0x10);
  }
  local_120 = param_2;
  local_118 = param_1;
  local_110 = param_3;
  if (((_Size == 0) || (iVar2 = memcmp(_Buf1,"worldreport",_Size), iVar2 == 0)) &&
     (*(longlong *)(param_1 + 0x10) == 0xb)) {
    local_f0 = 0xf;
    local_f8 = 0;
    local_108[0] = (undefined8 ***)((ulonglong)local_108[0] & 0xffffffffffffff00);
    FUN_140004e60(local_108,"world_name",10);
    lVar3 = FUN_1400a6e18();
    uVar4 = FUN_1401b58e4(*(undefined8 *)(*(longlong *)(lVar3 + 0xb10) + 0x128),&local_c8);
    FUN_1401f359c(param_2,local_140,local_108);
    FID_conflict_operator_(local_140[0] + 8,uVar4);
    if (0xf < local_b0) {
      FUN_140004184(CONCAT71(uStack_c7,local_c8),local_b0 + 1,1);
    }
    local_b0 = 0xf;
    local_b8 = 0;
    local_c8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    if (0xf < local_f0) {
      FUN_140004184(local_108[0],local_f0 + 1,1);
    }
    local_f0 = 0xf;
    local_f8 = 0;
    local_108[0] = (undefined8 ***)((ulonglong)local_108[0] & 0xffffffffffffff00);
    FUN_140004e60(local_108,"grow_id",7);
    lVar3 = FUN_1400a6e18();
    lVar3 = FUN_1401a9618(*(undefined8 *)(lVar3 + 0xb10));
    uVar4 = FUN_140031558(&local_c8,*(undefined4 *)(lVar3 + 0x1e4));
    FUN_1401f359c(param_2,local_140,local_108);
    FID_conflict_operator_(local_140[0] + 8,uVar4);
    if (0xf < local_b0) {
      FUN_140004184(CONCAT71(uStack_c7,local_c8),local_b0 + 1,1);
    }
    local_b0 = 0xf;
    local_b8 = 0;
    local_c8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    if (0xf < local_f0) {
      FUN_140004184(local_108[0],local_f0 + 1,1);
    }
    local_b0 = 0xf;
    local_b8 = 0;
    local_c8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(&local_c8,"grow_id",7);
    local_f0 = 0xf;
    local_f8 = 0;
    local_108[0] = (undefined8 ***)((ulonglong)local_108[0] & 0xffffffffffffff00);
    FUN_140004e60(local_108,"_grow_token",0xb);
    FUN_1401f359c(param_2,local_140,&local_c8);
    uVar4 = FUN_140031458(local_68,local_140[0] + 8,"S#c~20.j%4");
    uVar4 = FUN_140094abc(&local_88,uVar4);
    FUN_1401f359c(param_2,local_140,local_108);
    FID_conflict_operator_(local_140[0] + 8,uVar4);
    if (0xf < local_70) {
      FUN_140004184(CONCAT71(uStack_87,local_88),local_70 + 1,1);
    }
    local_70 = 0xf;
    local_78 = 0;
    local_88 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    if (0xf < local_f0) {
      FUN_140004184(local_108[0],local_f0 + 1,1);
    }
    local_f0 = 0xf;
    local_f8 = 0;
    local_108[0] = (undefined8 ***)((ulonglong)local_108[0] & 0xffffffffffffff00);
    if (0xf < local_b0) {
      FUN_140004184(CONCAT71(uStack_c7,local_c8),local_b0 + 1,1);
    }
    local_d0 = 0xf;
    local_d8 = 0;
    local_e8[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(local_e8,"api.growtopiagame.com",0x15);
    local_90 = 0xf;
    local_98 = 0;
    local_a8[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(local_a8,"api/v1/report/world",0x13);
    DAT_14040b494 = DAT_14040b494 + 0x41;
    local_108[0] = local_140;
    local_130 = &local_88;
    FUN_1401dcedc(local_140,param_2,local_148);
    local_70 = 0xf;
    local_78 = 0;
    local_88 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004d38(&local_88,local_a8,0,0xffffffffffffffff);
    local_b0 = 0xf;
    local_b8 = 0;
    local_c8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004d38(&local_c8,local_e8,0,0xffffffffffffffff);
    FUN_1402a6480(&local_c8,&local_88,local_140);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_a8);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_e8);
  }
  cVar1 = FUN_1401b4fbc(param_1,"reportthisplayer");
  if (cVar1 != '\0') {
    local_90 = 0xf;
    local_98 = 0;
    local_a8[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(local_a8);
    local_d8 = 0;
    local_d0 = 0;
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_e8,false,0);
    FUN_140004d38(local_e8,param_3,0,0xffffffffffffffff);
    FUN_1400921a8(local_68,local_e8,1,0x7c);
    FUN_1401f359c(param_2,local_140);
    FID_conflict_operator_(local_140[0] + 8);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_68);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_a8);
    local_d8 = 0;
    local_d0 = 0;
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_e8,false,0);
    FUN_140004e60(local_e8,"grow_id",7);
    lVar3 = FUN_1400a6e18();
    lVar3 = FUN_1401a9618(*(undefined8 *)(lVar3 + 0xb10));
    FUN_140031558(local_68,*(undefined4 *)(lVar3 + 0x1e4));
    FUN_1401f359c(param_2,local_140);
    FID_conflict_operator_(local_140[0] + 8);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_68);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_e8);
    local_98 = 0;
    local_90 = 0;
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_a8,false,0);
    FUN_140004e60(local_a8);
    local_d8 = 0;
    local_d0 = 0;
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_e8,false,0);
    FUN_140004e60(local_e8,"_grow_token",0xb);
    FUN_1401f359c(param_2,local_140,local_a8);
    uVar4 = FUN_140031458(local_68,local_140[0] + 8,"S#c~20.j%4");
    uVar4 = FUN_140094abc(local_108,uVar4);
    FUN_1401f359c(param_2,local_140,local_e8);
    FID_conflict_operator_(local_140[0] + 8,uVar4);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
              ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_108);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_e8);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_a8);
    DAT_14040b494 = DAT_14040b494 + 1;
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    basic_string<char,std::char_traits<char>,std::allocator<char>_>
              (&local_c8,"api.growtopiagame.com");
    DAT_14040b498 = DAT_14040b498 + 183652.0;
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_88,"api/v1/report/user");
    local_140[0] = local_108;
    local_130 = local_e8;
    FUN_1401dcedc(local_108);
    local_d8 = 0;
    local_d0 = 0;
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_e8,false,0);
    FUN_140004d38(local_e8,&local_88,0,0xffffffffffffffff);
    local_98 = 0;
    local_90 = 0;
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_a8,false,0);
    FUN_140004d38(local_a8,&local_c8,0,0xffffffffffffffff);
    FUN_1402a6480(local_a8,local_e8,local_108);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_88);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_c8);
  }
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(param_1);
  FUN_140038dd0(param_2,local_140,*(undefined8 *)*param_2,(undefined8 *)*param_2);
  FUN_140004184(*param_2,1,0x60);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(param_3);
  return;
}
