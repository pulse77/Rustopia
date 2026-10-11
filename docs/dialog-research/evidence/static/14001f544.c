void FUN_14001f544(longlong param_1,undefined8 param_2)

{
  longlong *plVar1;
  
  plVar1 = (longlong *)**(longlong **)(param_1 + 0x68);
  if (plVar1 != *(longlong **)(param_1 + 0x68)) {
    do {
      FUN_140020c4c(param_2,plVar1 + 2);
      FUN_14001f544(plVar1[2],param_2);
      plVar1 = (longlong *)*plVar1;
    } while (plVar1 != (longlong *)*(longlong *)(param_1 + 0x68));
  }
  return;
}
