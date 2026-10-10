
void FUN_140256624(longlong param_1)

{
  longlong *plVar1;
  
  plVar1 = (longlong *)**(longlong **)(param_1 + 0x18);
  if (plVar1 != *(longlong **)(param_1 + 0x18)) {
    do {
      if (*(char *)(plVar1[2] + 0x4c) == '\0') {
        (**(code **)(*(longlong *)plVar1[2] + 0x10))();
      }
      plVar1 = (longlong *)*plVar1;
    } while (plVar1 != (longlong *)*(longlong *)(param_1 + 0x18));
  }
  return;
}


