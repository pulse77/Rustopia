
void FUN_140c3c8a0(undefined4 param_1,undefined8 param_2,longlong param_3)

{
  longlong lVar1;
  longlong lVar2;
  undefined1 *puVar3;
  undefined1 *puVar4;

  if (param_3 != 0) {
    lVar1 = func_0x000140c40860(param_2);
    lVar1 = func_0x0001412a0820(0,lVar1 + 5,1);
    **(undefined4 **)(lVar1 + 0x10) = param_1;
    lVar2 = func_0x000140c40850(param_2);
    puVar3 = (undefined1 *)func_0x000140b45240(param_2);
    puVar4 = (undefined1 *)(*(longlong *)(lVar1 + 0x10) + 4);
    for (; lVar2 != 0; lVar2 = lVar2 + -1) {
      *puVar4 = *puVar3;
      puVar3 = puVar3 + 1;
      puVar4 = puVar4 + 1;
    }
    if (param_3 == 0) {
      func_0x0001411a6480(&UNK_141d4cbc0);
    }
    func_0x0001412a1a90(param_3,0,lVar1);
  }
  return;
}
