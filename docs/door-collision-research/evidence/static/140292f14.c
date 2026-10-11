/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_140292f14(longlong param_1,longlong param_2)

{
  undefined2 uVar1;
  short sVar2;
  ushort uVar3;
  char cVar4;
  undefined8 uVar5;
  longlong lVar6;
  longlong lVar7;
  undefined1 auStack_58 [32];
  undefined8 local_38;
  undefined8 local_30 [3];
  ulonglong local_18;
  ulonglong local_10;
  
  local_38 = 0xfffffffffffffffe;
  local_10 = DAT_1403fff60 ^ (ulonglong)auStack_58;
  *(undefined1 *)(param_2 + 0x278) = 1;
  DAT_14050bde8 = DAT_14050bde8 + 7.0;
  uVar1 = *(undefined2 *)(param_1 + 4);
  uVar5 = FUN_1400a20d8();
  uVar5 = FUN_140278860(uVar5,uVar1);
  cVar4 = FUN_14027def4(uVar5);
  if (cVar4 != '\0') {
    FUN_14029c5ac(param_2,param_1);
  }
  if (((*(longlong *)(param_1 + 0x28) != 0) &&
      (*(char *)(*(longlong *)(param_1 + 0x28) + 8) == '\x01')) ||
     (cVar4 = FUN_14028efac(param_1), cVar4 != '\0')) {
    FUN_14029b984(param_2,param_1);
    return;
  }
  DAT_14050bde4 = DAT_14050bde4 + 0x46;
  if (*(short *)(param_1 + 4) == 0xe2) {
    FUN_14029bb68(param_2,param_1);
    return;
  }
  cVar4 = FUN_14028ed00(param_1);
  if (cVar4 != '\0') {
    FUN_14029bcc0(param_2,param_1);
    return;
  }
  if (*(short *)(param_1 + 4) == 0xea6) {
    FUN_14029bbec(param_2,param_1);
    return;
  }
  if (*(short *)(param_1 + 4) == 0xe20) {
    FUN_14029bce8(param_2,param_1);
    return;
  }
  if (*(short *)(param_1 + 4) == 0x4fc) {
    FUN_14029bc0c(param_2,param_1);
    return;
  }
  cVar4 = FUN_14028ed80(param_1);
  if (cVar4 != '\0') {
    FUN_14029bd08(param_2,param_1);
    return;
  }
  if (*(short *)(param_1 + 4) == 0x188a) {
    FUN_14029bd28(param_2,param_1);
    return;
  }
  if (*(short *)(param_1 + 4) == 0x180c) {
    FUN_14029be5c(param_2,param_1);
    DAT_14050bde8 = DAT_14050bde8 + 9.0;
    return;
  }
  cVar4 = FUN_14028eddc(param_1);
  if (cVar4 != '\0') {
    FUN_14029bf0c(param_2,param_1);
    return;
  }
  cVar4 = FUN_14028ee1c(param_1);
  if (cVar4 != '\0') {
    FUN_14029bfd4(param_2,param_1);
    return;
  }
  sVar2 = *(short *)(param_1 + 4);
  if (sVar2 == 0x1296) {
    FUN_14029bc2c(param_2,param_1);
    return;
  }
  if (sVar2 == 0x1380) {
    FUN_14029bc84(param_2,param_1);
    return;
  }
  if ((*(longlong *)(param_1 + 0x28) != 0) &&
     (*(char *)(*(longlong *)(param_1 + 0x28) + 8) == '\x03')) {
    FUN_14029bb88(param_2,param_1);
    return;
  }
  if ((sVar2 == 0x59c) || (sVar2 == 0x2036)) {
    FUN_14029a80c(param_2,param_1);
    return;
  }
  if (sVar2 == 0x818) {
    FUN_14029c098(param_2,param_1);
    return;
  }
  if (sVar2 == 0xc00) {
    FUN_14029c0d0(param_2,param_1);
    return;
  }
  DAT_14050bde4 = DAT_14050bde4 + 0x39;
  if ((*(longlong *)(param_1 + 0x28) != 0) && (*(char *)(*(longlong *)(param_1 + 0x28) + 8) == '\v')
     ) {
    FUN_14029a638(param_2,param_1);
    return;
  }
  if (*(short *)(param_1 + 4) == 0xc80) {
    FUN_14029c0f0(param_2,param_1);
    return;
  }
  cVar4 = FUN_140272018(*(undefined2 *)(param_1 + 4));
  if (cVar4 != '\0') {
    FUN_14029c498(param_2,param_1);
    return;
  }
  if (((ushort)(*(short *)(param_1 + 4) - 0x8c2U) < 9) && (*(longlong *)(param_1 + 0x28) != 0)) {
    lVar6 = FUN_140293b98(local_30,(int)(*(ushort *)(param_1 + 4) - 0x8c2) / 2 + 0x31);
    lVar7 = *(longlong *)(param_1 + 0x28) + 0x10;
    if (lVar7 != lVar6) {
      FUN_140004d38(lVar7,lVar6,0,0xffffffffffffffff);
    }
    if (local_18 < 0x10) {
      return;
    }
    FUN_140004184(local_30[0],local_18 + 1,1);
    return;
  }
  cVar4 = FUN_14028f244(param_1);
  if ((cVar4 != '\0') || ((uVar3 = *(ushort *)(param_1 + 4), uVar3 == 0xcc6 || (uVar3 == 0xda8)))) {
    FUN_14029c12c(param_2,param_1);
    return;
  }
  if (uVar3 == 0xcf4) {
    FUN_14029c1dc(param_2,param_1);
    return;
  }
  if (uVar3 == 0x10f8) {
    FUN_14029c218(param_2,param_1);
    return;
  }
  if (uVar3 == 0x1f54) {
    FUN_14029c254(param_2,param_1);
    return;
  }
  if ((*(longlong *)(param_1 + 0x28) != 0) && (*(char *)(*(longlong *)(param_1 + 0x28) + 8) == '?'))
  {
    FUN_14029c390(param_2,param_1);
    return;
  }
  if (uVar3 == 0x1746) {
    FUN_14029aa8c(param_2,param_1);
    return;
  }
  if (uVar3 == 0x17c4) {
    FUN_14029aae4(param_2,param_1);
    return;
  }
  if (uVar3 == 0x17bc) {
    FUN_14029c3b0(param_2,param_1);
    return;
  }
  lVar6 = FUN_1400a20d8();
  if (*(int *)((ulonglong)uVar3 * 0x378 + 4 + *(longlong *)(lVar6 + 8)) == 0x78) {
    FUN_14029c4c4(param_2,param_1);
    return;
  }
  cVar4 = FUN_14027df40(*(undefined2 *)(param_1 + 4));
  if (cVar4 != '\0') {
    FUN_14029c58c(param_2,param_1);
    return;
  }
  cVar4 = FUN_14028f1e8(param_1);
  if (cVar4 != '\0') {
    FUN_14029baa0(param_2,param_1);
    return;
  }
  if (*(short *)(param_1 + 6) == 0x1ad0) {
    FUN_14029babc(param_2,param_1);
    return;
  }
  uVar3 = *(ushort *)(param_1 + 4);
  lVar6 = FUN_1400a20d8();
  cVar4 = FUN_14027dfb0((ulonglong)uVar3 * 0x378 + *(longlong *)(lVar6 + 8));
  if (cVar4 != '\0') {
    FUN_14029c5e4(param_2,param_1);
    return;
  }
  if (*(short *)(param_1 + 4) == 0x1ce2) {
    FUN_14029c68c(param_2,param_1);
    return;
  }
  if (*(short *)(param_1 + 4) != 0x1d64) {
    return;
  }
  FUN_14029c74c(param_2,param_1);
  return;
}
