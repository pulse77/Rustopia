
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_1402566b4(longlong param_1)

{
  longlong *plVar1;
  
  DAT_14040b948 = DAT_14040b948 + 9.0;
  plVar1 = (longlong *)**(longlong **)(param_1 + 0x18);
  if (plVar1 != *(longlong **)(param_1 + 0x18)) {
    do {
      if (*(char *)(plVar1[2] + 0x4c) == '\0') {
        (**(code **)(*(longlong *)plVar1[2] + 8))();
      }
      plVar1 = (longlong *)*plVar1;
      _DAT_14040b944 = _DAT_14040b944 + 1;
    } while (plVar1 != (longlong *)*(longlong *)(param_1 + 0x18));
  }
  return;
}


