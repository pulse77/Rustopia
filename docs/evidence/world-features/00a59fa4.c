/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* WorldRenderer::ForceBackground(eWeatherType) */

void __thiscall WorldRenderer::ForceBackground(WorldRenderer *this,int param_2)

{
  uint uVar1;
  long lVar2;
  int iVar3;
  Tile *pTVar4;
  Background_Haze *pBVar5;
  Background_Pineapple *this_00;
  Background_Blocks *this_01;
  Background_DigitalRain *this_02;
  Background_Default *pBVar6;
  uint uVar7;
  uint uVar8;
  int iVar9;
  int iVar10;
  long lVar11;
  Background_Mascot *pBVar12;
  undefined4 local_48;
  undefined4 local_44;
  undefined4 local_3c;
  long local_38;

  lVar2 = ___stack_chk_guard;
  local_38 = ___stack_chk_guard;
  if (param_2 == 0x29) {
    if (*(long *)(*(long *)(this + 8) + 0x108) == 0) {
      iVar3 = 0;
    }
    else {
      lVar11 = *(long *)(*(long *)(*(long *)(this + 8) + 0x108) + 0x28);
      if (lVar11 == 0) {
        iVar3 = 0;
      }
      else {
        iVar3 = *(int *)(lVar11 + 0xac);
      }
    }
    param_2 = 0;
    if (iVar3 != 0) {
      param_2 = 0x29;
    }
  }
  if ((int)*(ulong *)(this + 0xc0) == param_2) {
    if (param_2 < 0x22) {
      if (param_2 == 0x1c) {
        local_3c = 0;
        lVar11 = WorldTileMap::FindNextTileByItemID
                           ((WorldTileMap *)(*(long *)(this + 8) + 0x10),0xe6e,&local_3c);
        if ((lVar11 == 0) || (*(long *)(lVar11 + 0x28) == 0)) {
          pBVar5 = *(Background_Haze **)(this + 0xb8);
          uVar7 = 0xff;
          uVar8 = 0x80;
          iVar3 = 0x40;
        }
        else {
          uVar1 = *(uint *)(*(long *)(lVar11 + 0x28) + 0x34);
          pBVar5 = *(Background_Haze **)(this + 0xb8);
          uVar7 = uVar1 >> 8 & 0xff;
          uVar8 = uVar1 >> 0x10 & 0xff;
          iVar3 = (int)uVar1 >> 0x18;
        }
        Background_Haze::SetColor(pBVar5,uVar7,uVar8,iVar3);
        lVar11 = *(long *)(this + 0xb8);
      }
      else {
        if (param_2 != 0x1d) goto LAB_00a5a7a8;
        local_3c = 0;
        pTVar4 = (Tile *)WorldTileMap::FindNextTileByItemID
                                   ((WorldTileMap *)(*(long *)(this + 8) + 0x10),0xef8,&local_3c);
        Background_Pineapple::SetupFromTile(*(Background_Pineapple **)(this + 0xb8),pTVar4);
        lVar11 = *(long *)(this + 0xb8);
      }
    }
    else {
      if (param_2 != 0x22) {
        if (param_2 == 0x29) {
          pBVar12 = *(Background_Mascot **)(this + 0xb8);
          local_3c = 0;
          pTVar4 = (Tile *)WorldTileMap::FindNextTileByItemID
                                     ((WorldTileMap *)(*(long *)(this + 8) + 0x10),0x1888,&local_3c)
          ;
          if ((((pBVar12 != (Background_Mascot *)0x0) && (pTVar4 != (Tile *)0x0)) &&
              (*(long *)(*(long *)(this + 8) + 0x108) != 0)) &&
             (lVar11 = *(long *)(*(long *)(*(long *)(this + 8) + 0x108) + 0x28), lVar11 != 0)) {
            iVar3 = *(int *)(lVar11 + 0xac);
            Background_Mascot::SetupFromTile(pBVar12,pTVar4,(int)(short)iVar3,iVar3 >> 0x10);
          }
        }
        else if (param_2 == 0x2a) {
          local_3c = 0;
          pTVar4 = (Tile *)WorldTileMap::FindNextTileByItemID
                                     ((WorldTileMap *)(*(long *)(this + 8) + 0x10),0x1ac6,&local_3c)
          ;
          Background_DigitalRain::SetupFromTile(*(Background_DigitalRain **)(this + 0xb8),pTVar4);
        }
        goto LAB_00a5a7a8;
      }
      local_3c = 0;
                    /* try { // try from 00a5a12c to 00b5a13f has its CatchHandler @ 00a5ba08 */
      pTVar4 = (Tile *)WorldTileMap::FindNextTileByItemID
                                 ((WorldTileMap *)(*(long *)(this + 8) + 0x10),5000,&local_3c);
                    /* try { // try from 00a5a140 to 00b5a14f has its CatchHandler @ 00a5ba0c */
      Background_Blocks::SetupFromTile(*(Background_Blocks **)(this + 0xb8),pTVar4);
      lVar11 = *(long *)(this + 0xb8);
                    /* try { // try from 00a5a150 to 00b5a923 has its CatchHandler @ 00a561d8 */
    }
    *(undefined4 *)(lVar11 + 0x1c) = 0x3f800000;
    goto LAB_00a5a7a8;
  }
  if ((*(ulong *)(this + 0xc0) & 0xff00000000) != 0) goto LAB_00a5a7a8;
  *(int *)(this + 0xc0) = param_2;
  if (*(long **)(this + 0xb8) != (long *)0x0) {
    (**(code **)(**(long **)(this + 0xb8) + 8))();
    *(undefined8 *)(this + 0xb8) = 0;
  }
  switch(param_2) {
  case 1:
    pBVar6 = operator_new(0x1d8);
    Background_Sunset::Background_Sunset((Background_Sunset *)pBVar6);
    break;
  case 2:
  case 0x10:
  case 0x11:
    pBVar6 = operator_new(0x210);
    iVar3 = World::GetActiveWeatherType(*(World **)(this + 8));
    Background_Night::Background_Night((Background_Night *)pBVar6,iVar3);
    break;
  case 3:
    pBVar6 = operator_new(0x1e8);
    Background_Desert::Background_Desert((Background_Desert *)pBVar6);
    break;
  default:
    pBVar6 = operator_new(0x120);
    Background_Default::Background_Default(pBVar6);
    break;
  case 5:
    pBVar6 = operator_new(400);
    Background_City::Background_City((Background_City *)pBVar6);
    break;
  case 6:
    pBVar6 = operator_new(0x220);
    Background_Harvest::Background_Harvest((Background_Harvest *)pBVar6);
    break;
  case 7:
    pBVar6 = operator_new(0x200);
    Background_Mars::Background_Mars((Background_Mars *)pBVar6);
    break;
  case 8:
    pBVar6 = operator_new(0x2b0);
    Background_Spooky::Background_Spooky((Background_Spooky *)pBVar6);
    break;
  case 9:
    pBVar6 = operator_new(0x108);
    Background_Maw::Background_Maw((Background_Maw *)pBVar6);
    break;
  case 10:
    pBVar6 = operator_new(0xa0);
    Background_Blank::Background_Blank((Background_Blank *)pBVar6);
    break;
  case 0xb:
    pBVar6 = operator_new(0x138);
    Background_Snow::Background_Snow((Background_Snow *)pBVar6);
    break;
  case 0xc:
    pBVar6 = operator_new(0x150);
    Background_Growch::Background_Growch((Background_Growch *)pBVar6);
    break;
  case 0xd:
    pBVar6 = operator_new(0x140);
    Background_GrowchHappy::Background_GrowchHappy((Background_GrowchHappy *)pBVar6);
    break;
  case 0xe:
    pBVar6 = operator_new(0x618);
    Background_Undersea::Background_Undersea((Background_Undersea *)pBVar6);
    break;
  case 0xf:
    pBVar6 = operator_new(0x188);
    Background_Warp::Background_Warp((Background_Warp *)pBVar6);
    break;
  case 0x12:
    pBVar6 = operator_new(0x138);
    Background_Party::Background_Party((Background_Party *)pBVar6);
    break;
  case 0x13:
    pBVar6 = operator_new(0xe0);
    Background_Pineapple::Background_Pineapple((Background_Pineapple *)pBVar6);
    break;
  case 0x14:
    pBVar6 = operator_new(0x138);
    Background_NightSnow::Background_NightSnow((Background_NightSnow *)pBVar6);
    break;
  case 0x15:
    pBVar6 = operator_new(0x120);
    Background_Default::Background_Default(pBVar6);
    *(Background_Default **)(this + 0xb8) = pBVar6;
    pBVar6[0x9c] = (Background_Default)0x1;
    goto LAB_00a5a770;
  case 0x16:
    pBVar6 = operator_new(0x288);
    Background_Wolf::Background_Wolf((Background_Wolf *)pBVar6);
    break;
  case 0x18:
    pBVar5 = operator_new(0x1f8);
    Background_Haze::Background_Haze(pBVar5);
    *(Background_Haze **)(this + 0xb8) = pBVar5;
    iVar9 = 0;
    iVar3 = 0xff;
    goto LAB_00a5a45c;
  case 0x19:
    pBVar5 = operator_new(0x1f8);
    Background_Haze::Background_Haze(pBVar5);
    *(Background_Haze **)(this + 0xb8) = pBVar5;
    Background_Haze::SetColor(pBVar5,0xff,0x80,0x40);
    *(undefined1 *)(*(long *)(this + 0xb8) + 0x11c) = 1;
    goto LAB_00a5a770;
  case 0x1a:
    pBVar5 = operator_new(0x1f8);
    Background_Haze::Background_Haze(pBVar5);
    *(Background_Haze **)(this + 0xb8) = pBVar5;
    iVar3 = 0x40;
    iVar9 = 0xff;
    iVar10 = 0x40;
    goto LAB_00a5a460;
  case 0x1b:
    pBVar5 = operator_new(0x1f8);
    Background_Haze::Background_Haze(pBVar5);
    *(Background_Haze **)(this + 0xb8) = pBVar5;
    iVar3 = 0;
    iVar9 = 0xff;
LAB_00a5a45c:
    iVar10 = 0xff;
LAB_00a5a460:
    Background_Haze::SetColor(pBVar5,iVar3,iVar9,iVar10);
    goto LAB_00a5a770;
  case 0x1c:
    pBVar5 = operator_new(0x1f8);
    Background_Haze::Background_Haze(pBVar5);
    *(Background_Haze **)(this + 0xb8) = pBVar5;
    local_3c = 0;
    lVar11 = WorldTileMap::FindNextTileByItemID
                       ((WorldTileMap *)(*(long *)(this + 8) + 0x10),0xe6e,&local_3c);
    if ((lVar11 == 0) || (*(long *)(lVar11 + 0x28) == 0)) {
      Background_Haze::SetColor(*(Background_Haze **)(this + 0xb8),0xff,0x80,0x40);
    }
    else {
      uVar7 = *(uint *)(*(long *)(lVar11 + 0x28) + 0x34);
      Background_Haze::SetColor
                (*(Background_Haze **)(this + 0xb8),uVar7 >> 8 & 0xff,uVar7 >> 0x10 & 0xff,
                 (int)uVar7 >> 0x18);
    }
    goto LAB_00a5a770;
  case 0x1d:
    this_00 = operator_new(0xe0);
    Background_Pineapple::Background_Pineapple(this_00);
    *(Background_Pineapple **)(this + 0xb8) = this_00;
    local_3c = 0;
    pTVar4 = (Tile *)WorldTileMap::FindNextTileByItemID
                               ((WorldTileMap *)(*(long *)(this + 8) + 0x10),0xef8,&local_3c);
    Background_Pineapple::SetupFromTile(*(Background_Pineapple **)(this + 0xb8),pTVar4);
    goto LAB_00a5a770;
  case 0x1e:
    pBVar6 = operator_new(0x200);
    Background_Pagoda::Background_Pagoda((Background_Pagoda *)pBVar6,0x1e);
    break;
  case 0x1f:
    pBVar5 = operator_new(0x1f8);
    Background_Haze::Background_Haze(pBVar5);
    *(Background_Haze **)(this + 0xb8) = pBVar5;
    pBVar5[0x11d] = (Background_Haze)0x1;
    Background_Haze::SetColor(pBVar5,0x40,0xff,0x40);
    *(undefined1 *)(*(long *)(this + 0xb8) + 0x11c) = 1;
    goto LAB_00a5a770;
  case 0x20:
    pBVar6 = operator_new(0x2108);
    Background_Jungle::Background_Jungle((Background_Jungle *)pBVar6);
    break;
  case 0x21:
    pBVar6 = operator_new(0x270);
    Background_BalloonWarz::Background_BalloonWarz((Background_BalloonWarz *)pBVar6);
    break;
  case 0x22:
    this_01 = operator_new(0xb0);
    Background_Blocks::Background_Blocks(this_01);
    *(Background_Blocks **)(this + 0xb8) = this_01;
    local_3c = 0;
    pTVar4 = (Tile *)WorldTileMap::FindNextTileByItemID
                               ((WorldTileMap *)(*(long *)(this + 8) + 0x10),5000,&local_3c);
    Background_Blocks::SetupFromTile(*(Background_Blocks **)(this + 0xb8),pTVar4);
    goto LAB_00a5a770;
  case 0x23:
    pBVar6 = operator_new(0x390);
    Background_Autumn::Background_Autumn((Background_Autumn *)pBVar6);
    break;
  case 0x24:
    pBVar6 = operator_new(0x270);
    Background_Heart::Background_Heart((Background_Heart *)pBVar6);
    break;
  case 0x25:
    pBVar6 = operator_new(0x270);
    Background_StPatricks::Background_StPatricks((Background_StPatricks *)pBVar6);
    break;
  case 0x26:
    pBVar6 = operator_new(0x270);
    Background_IceAge::Background_IceAge((Background_IceAge *)pBVar6);
    break;
  case 0x27:
    pBVar6 = operator_new(0x290);
    Background_Volcano::Background_Volcano((Background_Volcano *)pBVar6);
    break;
  case 0x28:
    pBVar6 = operator_new(0x288);
    Background_FloatingIslands::Background_FloatingIslands((Background_FloatingIslands *)pBVar6);
    break;
  case 0x29:
    pBVar12 = operator_new(0x348);
    Background_Mascot::Background_Mascot(pBVar12);
    *(Background_Mascot **)(this + 0xb8) = pBVar12;
    local_3c = 0;
    pTVar4 = (Tile *)WorldTileMap::FindNextTileByItemID
                               ((WorldTileMap *)(*(long *)(this + 8) + 0x10),0x1888,&local_3c);
    if (((pTVar4 != (Tile *)0x0) && (*(long *)(*(long *)(this + 8) + 0x108) != 0)) &&
       (lVar11 = *(long *)(*(long *)(*(long *)(this + 8) + 0x108) + 0x28), lVar11 != 0)) {
      iVar3 = *(int *)(lVar11 + 0xac);
      Background_Mascot::SetupFromTile(pBVar12,pTVar4,(int)(short)iVar3,iVar3 >> 0x10);
    }
    goto LAB_00a5a770;
  case 0x2a:
    this_02 = operator_new(0x140);
    Background_DigitalRain::Background_DigitalRain(this_02);
    *(Background_DigitalRain **)(this + 0xb8) = this_02;
    local_3c = 0;
    pTVar4 = (Tile *)WorldTileMap::FindNextTileByItemID
                               ((WorldTileMap *)(*(long *)(this + 8) + 0x10),0x1ac6,&local_3c);
    Background_DigitalRain::SetupFromTile(*(Background_DigitalRain **)(this + 0xb8),pTVar4);
    goto LAB_00a5a770;
  case 0x2b:
    pBVar6 = operator_new(0x120);
    Background_Monochrome::Background_Monochrome((Background_Monochrome *)pBVar6);
    break;
  case 0x2c:
    pBVar6 = operator_new(0x1c0);
    Background_Treasure::Background_Treasure((Background_Treasure *)pBVar6);
    break;
  case 0x2d:
    pBVar6 = operator_new(0xf0);
    Background_Surgery::Background_Surgery((Background_Surgery *)pBVar6);
    break;
  case 0x2e:
    pBVar6 = operator_new(0x120);
    Background_Bountiful::Background_Bountiful((Background_Bountiful *)pBVar6);
  }
  *(Background_Default **)(this + 0xb8) = pBVar6;
LAB_00a5a770:
  local_48 = *(undefined4 *)(this + 0x98);
  local_44 = *(undefined4 *)(this + 0x9c);
  (**(code **)(**(long **)(this + 0xb8) + 0x30))(*(long **)(this + 0xb8),&local_48);
  (**(code **)(**(long **)(this + 0xb8) + 0x18))(*(long **)(this + 0xb8),1);
LAB_00a5a7a8:
  if (lVar2 == local_38) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
