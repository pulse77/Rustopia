/* WorldTileMap::ChooseVisual(Tile*) */

void __thiscall WorldTileMap::ChooseVisual(WorldTileMap *this,Tile *param_1)

{
  undefined2 uVar1;
  uint uVar2;
  ItemInfoManager *this_00;
  long lVar3;

  if (param_1 != (Tile *)0x0) {
    this_00 = (ItemInfoManager *)GetItemInfoManager();
    uVar2 = Tile::GetItemID(param_1);
    lVar3 = ItemInfoManager::GetItemByIDSafe(this_00,uVar2 & 0xffff);
    switch(*(undefined4 *)(lVar3 + 0x34)) {
    case 0:
    case 1:
    case 6:
      *(undefined2 *)(param_1 + 0xe) = 0;
      break;
    case 2:
      uVar1 = ChooseVisual_SmartEdge(this,param_1,0);
      *(undefined2 *)(param_1 + 0xe) = uVar1;
      break;
    case 3:
      if ((*(byte *)(lVar3 + 0x42) & 1) == 0) {
        uVar1 = ChooseVisual_SmartEdgeHoriz(this,param_1,false);
        *(undefined2 *)(param_1 + 0xe) = uVar1;
      }
      else {
        uVar1 = ChooseVisual_SmartEdgeHorizFlippable(this,param_1,false);
        *(undefined2 *)(param_1 + 0xe) = uVar1;
      }
      break;
    case 5:
      uVar1 = ChooseVisual_SmartEdgeOuter(this,param_1,false);
      *(undefined2 *)(param_1 + 0xe) = uVar1;
      break;
    case 7:
      if ((*(byte *)(lVar3 + 0x42) & 1) == 0) {
        uVar1 = ChooseVisual_SmartEdgeVert(this,param_1,false);
        *(undefined2 *)(param_1 + 0xe) = uVar1;
      }
      else {
        uVar1 = ChooseVisual_SmartEdgeVertFlippable(this,param_1,false);
        *(undefined2 *)(param_1 + 0xe) = uVar1;
      }
      break;
    case 8:
      uVar1 = ChooseVisual_SmartEdgeHorizCave(this,param_1,false);
      *(undefined2 *)(param_1 + 0xe) = uVar1;
    }
    lVar3 = GetItemInfoManager();
    switch(*(undefined4 *)(*(long *)(lVar3 + 8) + (ulong)*(ushort *)(param_1 + 6) * 0x198 + 0x34)) {
    case 0:
    case 1:
    case 6:
      *(undefined2 *)(param_1 + 0x10) = 0;
      break;
    case 2:
      uVar1 = ChooseVisual_SmartEdge(this,param_1,1);
      *(undefined2 *)(param_1 + 0x10) = uVar1;
      break;
    case 3:
      if ((*(byte *)(*(long *)(lVar3 + 8) + (ulong)*(ushort *)(param_1 + 6) * 0x198 + 0x42) & 1) ==
          0) {
        uVar1 = ChooseVisual_SmartEdgeHoriz(this,param_1,true);
        *(undefined2 *)(param_1 + 0x10) = uVar1;
      }
      else {
        uVar1 = ChooseVisual_SmartEdgeHorizFlippable(this,param_1,true);
        *(undefined2 *)(param_1 + 0x10) = uVar1;
      }
      break;
    case 5:
      uVar1 = ChooseVisual_SmartEdgeOuter(this,param_1,true);
      *(undefined2 *)(param_1 + 0x10) = uVar1;
      break;
    case 7:
      uVar1 = ChooseVisual_SmartEdgeVert(this,param_1,true);
      *(undefined2 *)(param_1 + 0x10) = uVar1;
      break;
    case 8:
      uVar1 = ChooseVisual_SmartEdgeHorizCave(this,param_1,true);
      *(undefined2 *)(param_1 + 0x10) = uVar1;
    }
  }
  return;
}
