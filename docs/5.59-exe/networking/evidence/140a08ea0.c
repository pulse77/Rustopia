
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_140a08ea0(longlong param_1,undefined8 *param_2,undefined4 param_3,longlong *param_4)

{
  int iVar1;
  undefined4 uVar2;
  longlong lVar3;
  undefined *puVar4;
  undefined8 *puVar5;
  undefined1 auStack_78 [32];
  undefined4 uStack_58;
  longlong *plStack_48;
  undefined8 *puStack_40;
  ulonglong uStack_38;

  uStack_38 = _DAT_142221bc0 ^ (ulonglong)auStack_78;
  *(undefined1 *)(param_1 + 0xcd) = 0;
  plStack_48 = param_4;
  puStack_40 = param_2;
  if ((undefined8 *)(param_1 + 0xa8) != param_2) {
    puVar5 = param_2;
    if (0xf < (ulonglong)param_2[3]) {
      puVar5 = (undefined8 *)*param_2;
    }
    func_0x00014063c390((undefined8 *)(param_1 + 0xa8),puVar5,param_2[2]);
  }
  *(undefined4 *)(param_1 + 200) = param_3;
  lVar3 = *param_4;
  *param_4 = 0;
  puVar5 = *(undefined8 **)(param_1 + 0xf8);
  *(longlong *)(param_1 + 0xf8) = lVar3;
  if (puVar5 != (undefined8 *)0x0) {
    (**(code **)*puVar5)(puVar5,1);
  }
  if (*(longlong *)(param_1 + 0x88) != 0) {
    func_0x0001412a0630();
    *(undefined8 *)(param_1 + 0x88) = 0;
  }
  *(undefined4 *)(param_1 + 0xa4) = 0;
  uStack_58 = 0;
  lVar3 = FUN_1412a0340(0,1,2,0);
  *(longlong *)(param_1 + 0x88) = lVar3;
  if (lVar3 == 0) {
    puVar4 = &UNK_141cfddd8;
  }
  else {
    *(undefined **)(lVar3 + 0xa90) = &UNK_1412a07a0;
    func_0x00014129e9b0(*(undefined8 *)(param_1 + 0x88));
    puVar5 = param_2;
    if (0xf < (ulonglong)param_2[3]) {
      puVar5 = (undefined8 *)*param_2;
    }
    func_0x0001412a4b40(param_1 + 0x80,puVar5);
    *(short *)(param_1 + 0x84) = (short)param_3;
    lVar3 = FUN_1412a00e0(*(undefined8 *)(param_1 + 0x88),param_1 + 0x80,2,0);
    *(longlong *)(param_1 + 0x90) = lVar3;
    if (lVar3 != 0) {
      func_0x0001412a2050(*(undefined8 *)(param_1 + 0x88));
      iVar1 = func_0x000140dca570(0);
      *(int *)(param_1 + 0x98) = iVar1 + 10000;
      uVar2 = func_0x000140dca570(0);
      *(undefined4 *)(param_1 + 0x9c) = uVar2;
      lVar3 = func_0x000140978910();
      *(undefined4 *)(lVar3 + 0xe50) = *(undefined4 *)(param_1 + 0x9c);
      *(undefined4 *)(param_1 + 0xa0) = 1;
      func_0x00014063c130(param_2);
      puVar5 = (undefined8 *)*param_4;
      if (puVar5 != (undefined8 *)0x0) {
        (**(code **)*puVar5)(puVar5,1);
      }
      goto LAB_140a0905e;
    }
    puVar4 = &UNK_141cfde18;
  }
  func_0x0001411a6480(puVar4);
  func_0x00014063c130(param_2);
  puVar5 = (undefined8 *)*param_4;
  if (puVar5 != (undefined8 *)0x0) {
    (**(code **)*puVar5)(puVar5,1);
  }
LAB_140a0905e:
  func_0x00014175e520(uStack_38 ^ (ulonglong)auStack_78);
  return;
}
