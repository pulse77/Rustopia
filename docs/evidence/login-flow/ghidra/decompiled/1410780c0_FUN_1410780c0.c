// function: FUN_1410780c0 @ 1410780c0
// callers:
// STRING 141078128 = H.L$pH3...cn
// STRING 141080a30 = H.\$.H.t$.WH..`H..z...H3.H.D$XH..3..|$0H.A...\.
// STRING 1411a6480 = H.L$.H.T$.L.D$.L.L$ SW.h(
// STRING 14175e520 = H;..6.
// STRING 142221bc0 = .d)]R.

void FUN_1410780c0(undefined8 param_1)

{
  undefined1 auStack_88 [48];
  undefined *puStack_58;
  undefined8 uStack_50;
  undefined **ppuStack_20;
  ulonglong uStack_18;
  
  uStack_18 = DAT_142221bc0 ^ (ulonglong)auStack_88;
  FUN_1411a6480(&UNK_141d68378);
  puStack_58 = &UNK_141d68830;
  ppuStack_20 = &puStack_58;
  uStack_50 = param_1;
  func_0x000141080a30(&puStack_58);
  if (ppuStack_20 != (undefined **)0x0) {
    (**(code **)(*ppuStack_20 + 0x20))(ppuStack_20,ppuStack_20 != &puStack_58);
  }
  FUN_14175e520(uStack_18 ^ (ulonglong)auStack_88);
  return;
}


