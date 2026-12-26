/* TouchHandlerArcadeComponent::OnInput(VariantList*) */
void __thiscall
TouchHandlerArcadeComponent::OnInput(TouchHandlerArcadeComponent *this,VariantList *param_1)
{
  undefined4 uVar1;
  undefined4 uVar2;
  uint uVar3;
  long lVar4;
  undefined4 uVar5;
  undefined4 uVar6;
  uint uVar7;
  int iVar8;
  BaseApp *this_00;
  ushort *puVar9;
  CL_Vec2 *extraout_x1;
  undefined4 *puVar10;
  undefined4 local_60;
  undefined4 uStack_5c;
  undefined4 local_58;
  undefined4 uStack_54;
  undefined4 local_50;
  undefined4 local_4c;
  long local_48;
  lVar4 = ___stack_chk_guard;
  puVar10 = &local_60;
                    /* try { // try from 00903824 to 00a0382b has its CatchHandler @ 00903b1c */
  local_48 = ___stack_chk_guard;
                    /* try { // try from 0090382c to 00a03c77 has its CatchHandler @ 009027c8 */
  if (*(int *)(param_1 + 0x30) == 0) {
    *(undefined4 *)(param_1 + 0x30) = 3;
    *(undefined8 *)(param_1 + 0x40) = 0;
    if (*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
          **)(param_1 + 0x58) !=
        (signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
         *)0x0) {
      boost::
      signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
      ::operator()(*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
                     **)(param_1 + 0x58),param_1 + 0x30);
    }
  }
  uVar1 = *(undefined4 *)(param_1 + 0x40);
  uVar2 = *(undefined4 *)(param_1 + 0x44);
  local_50 = uVar1;
  local_4c = uVar2;
  if (*(int *)(param_1 + 0x60) == 5) {
    uVar3 = *(uint *)(param_1 + 0x70);
    uVar7 = Message::GetGUIMessageType(param_1);
    if (uVar7 < 3) {
      this_00 = (BaseApp *)GetBaseApp();
      puVar9 = (ushort *)BaseApp::GetTouch(this_00,uVar3);
      if (((*puVar9 & 0xff) == 0) || (*(long *)(puVar9 + 0xc) == *(long *)(this + 0x28))) {
        if (*puVar9 < 0x100) {
          uVar7 = *(uint *)(this + 0xe0);
          iVar8 = Message::GetGUIMessageType(param_1);
          if ((uVar7 == 0xffffffff) || (uVar7 == uVar3)) {
            if (iVar8 == 2) {
              if (**(int **)(this + 0x100) == 0) {
                HandleClickMove(this,(CL_Vec2 *)&local_50,uVar3);
              }
            }
            else {
              if (iVar8 == 1) {
                HandleClickEnd(this,(CL_Vec2 *)&local_50,uVar3);
              }
              else {
                if ((iVar8 == 0) && (**(int **)(this + 0x100) == 0)) {
                  HandleClickStart(this,(CL_Vec2 *)&local_50,uVar3);
                }
              }
            }
          }
          else if (iVar8 == 2) {
            if (**(int **)(this + 0x100) == 0) {
              HandleClickMoveSecond(this,extraout_x1,uVar3);
            }
          }
          else if (iVar8 == 1) {
            if (*(uint *)(this + 0xe4) == uVar3) {
              *(undefined4 *)(this + 0xe4) = 0xffffffff;
              EndPinchIfNeeded(this);
            }
          }
          else if ((iVar8 == 0) && (**(int **)(this + 0x100) == 0)) {
            HandleClickStartSecond(this,(CL_Vec2 *)&local_50,uVar3);
          }
          goto LAB_00903a04;
        }
        if ((**(int **)(this + 200) != 1) ||
           (uVar5 = uVar1, uVar6 = uVar2, *(uint *)(this + 0xe0) != uVar3)) goto LAB_00903a04;
      }
      else {
        if ((**(int **)(this + 200) != 1) || (*(uint *)(this + 0xe0) != uVar3)) goto LAB_00903a04;
        puVar10 = &local_58;
        uVar5 = local_60;
        uVar6 = uStack_5c;
        local_58 = uVar1;
        uStack_54 = uVar2;
      }
      uStack_5c = uVar6;
      local_60 = uVar5;
      ReleaseClick(this,puVar10,uVar3);
    }
  }
LAB_00903a04:
  if (lVar4 != local_48) {
    __stack_chk_fail();
  }
  return;
}