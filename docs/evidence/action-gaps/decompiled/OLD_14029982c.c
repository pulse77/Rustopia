
void FUN_14029982c(undefined8 *param_1)

{
  undefined8 *puVar1;
  longlong *plVar2;
  longlong lVar3;
  longlong *plVar4;
  undefined1 local_res8 [8];
  undefined8 uVar5;
  
  uVar5 = 0xfffffffffffffffe;
  *param_1 = World::vftable;
  FUN_140299fc0();
  puVar1 = param_1 + 0x4b;
  FUN_14029da5c(puVar1,local_res8,*(undefined8 *)*puVar1,(undefined8 *)*puVar1,uVar5);
  FUN_140004184(*puVar1,1,0x28);
  plVar2 = (longlong *)param_1[0x49];
  plVar4 = (longlong *)*plVar2;
  *plVar2 = (longlong)plVar2;
  *(undefined8 *)(param_1[0x49] + 8) = param_1[0x49];
  param_1[0x4a] = 0;
  if (plVar4 != (longlong *)param_1[0x49]) {
    do {
      plVar2 = (longlong *)*plVar4;
      FUN_140004184(plVar4,1,0x18);
      plVar4 = plVar2;
    } while (plVar2 != (longlong *)param_1[0x49]);
  }
  FUN_140004184(param_1[0x49],1,0x18);
  plVar2 = (longlong *)param_1[0x47];
  plVar4 = (longlong *)*plVar2;
  *plVar2 = (longlong)plVar2;
  *(undefined8 *)(param_1[0x47] + 8) = param_1[0x47];
  param_1[0x48] = 0;
  if (plVar4 != (longlong *)param_1[0x47]) {
    do {
      plVar2 = (longlong *)*plVar4;
      FUN_140004184(plVar4,1,0x18);
      plVar4 = plVar2;
    } while (plVar2 != (longlong *)param_1[0x47]);
  }
  FUN_140004184(param_1[0x47],1,0x18);
  plVar2 = (longlong *)param_1[0x45];
  plVar4 = (longlong *)*plVar2;
  *plVar2 = (longlong)plVar2;
  *(undefined8 *)(param_1[0x45] + 8) = param_1[0x45];
  param_1[0x46] = 0;
  if (plVar4 != (longlong *)param_1[0x45]) {
    do {
      plVar2 = (longlong *)*plVar4;
      FUN_140004184(plVar4,1,0x18);
      plVar4 = plVar2;
    } while (plVar2 != (longlong *)param_1[0x45]);
  }
  FUN_140004184(param_1[0x45],1,0x18);
  plVar2 = (longlong *)param_1[0x43];
  plVar4 = (longlong *)*plVar2;
  *plVar2 = (longlong)plVar2;
  *(undefined8 *)(param_1[0x43] + 8) = param_1[0x43];
  param_1[0x44] = 0;
  if (plVar4 != (longlong *)param_1[0x43]) {
    do {
      plVar2 = (longlong *)*plVar4;
      FUN_140004184(plVar4,1,0x18);
      plVar4 = plVar2;
    } while (plVar2 != (longlong *)param_1[0x43]);
  }
  FUN_140004184(param_1[0x43],1,0x18);
  plVar2 = (longlong *)param_1[0x41];
  plVar4 = (longlong *)*plVar2;
  *plVar2 = (longlong)plVar2;
  *(undefined8 *)(param_1[0x41] + 8) = param_1[0x41];
  param_1[0x42] = 0;
  if (plVar4 != (longlong *)param_1[0x41]) {
    do {
      plVar2 = (longlong *)*plVar4;
      FUN_140004184(plVar4,1,0x18);
      plVar4 = plVar2;
    } while (plVar2 != (longlong *)param_1[0x41]);
  }
  FUN_140004184(param_1[0x41],1,0x18);
  plVar2 = (longlong *)param_1[0x3f];
  plVar4 = (longlong *)*plVar2;
  *plVar2 = (longlong)plVar2;
  *(undefined8 *)(param_1[0x3f] + 8) = param_1[0x3f];
  param_1[0x40] = 0;
  if (plVar4 != (longlong *)param_1[0x3f]) {
    do {
      plVar2 = (longlong *)*plVar4;
      FUN_140004184(plVar4,1,0x18);
      plVar4 = plVar2;
    } while (plVar2 != (longlong *)param_1[0x3f]);
  }
  FUN_140004184(param_1[0x3f],1,0x18);
  plVar2 = (longlong *)param_1[0x3d];
  plVar4 = (longlong *)*plVar2;
  *plVar2 = (longlong)plVar2;
  *(undefined8 *)(param_1[0x3d] + 8) = param_1[0x3d];
  param_1[0x3e] = 0;
  if (plVar4 != (longlong *)param_1[0x3d]) {
    do {
      plVar2 = (longlong *)*plVar4;
      FUN_140004184(plVar4,1,0x18);
      plVar4 = plVar2;
    } while (plVar2 != (longlong *)param_1[0x3d]);
  }
  FUN_140004184(param_1[0x3d],1,0x18);
  FUN_140256ff0(param_1 + 0x3b);
  FUN_140256ff0(param_1 + 0x39);
  FUN_14029d86c(param_1 + 0x36);
  FUN_140256ff0(param_1 + 0x34);
  lVar3 = param_1[0x1f];
  if (lVar3 != 0) {
    FUN_140004184(lVar3,param_1[0x21] - lVar3 >> 3,8);
    param_1[0x1f] = 0;
    param_1[0x20] = 0;
    param_1[0x21] = 0;
  }
  lVar3 = param_1[0x1c];
  if (lVar3 != 0) {
    FUN_140004184(lVar3,param_1[0x1e] - lVar3 >> 4,0x10);
    param_1[0x1c] = 0;
    param_1[0x1d] = 0;
    param_1[0x1e] = 0;
  }
  FUN_14029d990(param_1 + 0x1a);
  FUN_140004184(param_1[0x1a],1,0x38);
  FUN_140256ff0(param_1 + 0x18);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)(param_1 + 0x14));
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)(param_1 + 0xd));
  FUN_14029e1f4(param_1 + 9);
  FUN_14029ee40(param_1 + 2);
  return;
}


