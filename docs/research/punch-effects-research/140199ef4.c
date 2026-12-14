
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

int * FUN_140199ef4(int *param_1)

{
  ulonglong uVar1;
  undefined1 auVar2 [16];
  undefined8 *puVar3;
  undefined8 uVar4;
  undefined8 uVar5;
  ulonglong uVar6;
  __uint64 _Var7;
  ulonglong *puVar8;
  ulonglong *puVar9;
  ulonglong *puVar10;
  ulonglong uVar11;
  undefined1 auStackY_b8 [32];
  undefined1 local_78 [16];
  undefined8 local_68;
  undefined8 local_60;
  undefined8 local_58;
  undefined8 local_50 [3];
  ulonglong local_38;
  ulonglong local_30;

  local_58 = 0xfffffffffffffffe;
  local_30 = DAT_1403fff60 ^ (ulonglong)auStackY_b8;
  DAT_14040b310 = DAT_14040b310 + 1.0;
  *param_1 = 0x200;
  uVar1 = 0xffffffffffffffff;
  uVar6 = SUB168(ZEXT816(0x40) * ZEXT816(0x200),0);
  if (SUB168(ZEXT816(0x40) * ZEXT816(0x200),8) != 0) {
    uVar6 = uVar1;
  }
  _Var7 = uVar6 + 8;
  if (0xfffffffffffffff7 < uVar6) {
    _Var7 = uVar1;
  }
  puVar3 = operator_new(_Var7);
  puVar10 = (ulonglong *)0x0;
  puVar9 = puVar10;
  if (puVar3 != (undefined8 *)0x0) {
    *puVar3 = 0x200;
    _eh_vector_constructor_iterator_(puVar3 + 1,0x40,0x200,FUN_14015f6ec,FUN_14015f704);
    puVar9 = puVar3 + 1;
  }
  *(ulonglong **)(param_1 + 2) = puVar9;
  local_60 = 0xf;
  local_68 = 0;
  local_78[0] = 0;
  FUN_140004e60(local_78,"game/particles.rttex",0x14);
  uVar4 = FUN_1400a6e18();
  uVar4 = FUN_1400a5b5c(uVar4,local_50,local_78);
  uVar5 = FUN_140008a6c();
  uVar4 = FUN_14006970c(uVar5,uVar4,0);
  *(undefined8 *)(param_1 + 4) = uVar4;
  if (0xf < local_38) {
    FUN_140004184(local_50[0],local_38 + 1,1);
  }
  *(undefined4 *)(*(longlong *)(param_1 + 4) + 0x3c) = 2;
  FUN_140080d10(*(undefined8 *)(param_1 + 4),0);
  FUN_1400824f4(*(undefined8 *)(param_1 + 4),0x20,0x20);
  DAT_14040b310 = DAT_14040b310 + 263796.0;
  uVar11 = (ulonglong)*param_1;
  auVar2._8_8_ = 0;
  auVar2._0_8_ = uVar11;
  uVar6 = SUB168(ZEXT816(0x1f0) * auVar2,0);
  if (SUB168(ZEXT816(0x1f0) * auVar2,8) != 0) {
    uVar6 = uVar1;
  }
  _Var7 = uVar6 + 8;
  if (0xfffffffffffffff7 < uVar6) {
    _Var7 = uVar1;
  }
  puVar8 = operator_new(_Var7);
  puVar9 = puVar10;
  if (puVar8 != (ulonglong *)0x0) {
    *puVar8 = uVar11;
    _eh_vector_constructor_iterator_(puVar8 + 1,0x1f0,uVar11,FUN_14019c97c,FUN_14019caa4);
    puVar9 = puVar8 + 1;
  }
  *(ulonglong **)(param_1 + 6) = puVar9;
  puVar3 = operator_new(0x3908);
  if (puVar3 != (undefined8 *)0x0) {
    *puVar3 = 0x20;
    puVar10 = puVar3 + 1;
    _eh_vector_constructor_iterator_(puVar10,0x1c8,0x20,FUN_140178790,FUN_140178838);
  }
  *(ulonglong **)(param_1 + 8) = puVar10;
  DAT_14040b310 = DAT_14040b310 + 9.0;
  return param_1;
}
