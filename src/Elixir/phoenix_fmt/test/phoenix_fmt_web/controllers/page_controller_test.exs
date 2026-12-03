defmodule PhoenixFmtWeb.PageControllerTest do
  use PhoenixFmtWeb.ConnCase, async: true

  test "GET /healthz", %{conn: conn} do
    conn = get(conn, "/healthz")

    assert json_response(conn, 200) == %{"ok" => true}
  end

  test "GET / は日本語の画面で、外部 CDN を使わない", %{conn: conn} do
    conn = get(conn, "/")
    body = html_response(conn, 200)

    assert body =~ ~s(name="source")
    assert body =~ "整形"
    assert body =~ "lint"
    # S388: テーマの切り替え（明・暗・OS）とフレームワークの表示
    assert body =~ "id='gm-theme'"
    assert body =~ "class='gm-fw'"
    refute body =~ "https://"
    refute body =~ "http://"
  end

  # S400: 手元の data/logos にロゴがあるときだけ /gm-logo.svg が返る（無ければ 404。CI と同じ）
  test "GET /gm-logo.svg はロゴがあるときだけ", %{conn: conn} do
    dir = Path.join(System.tmp_dir!(), "phoenix_fmt_logos_#{System.unique_integer([:positive])}")
    File.mkdir_p!(dir)
    System.put_env("GLOBE_LOGOS_DIR", dir)

    try do
      assert get(conn, "/gm-logo.svg").status == 404
      File.write!(Path.join(dir, "phoenix.svg"), "<svg xmlns='http://www.w3.org/2000/svg'/>")
      res = get(conn, "/gm-logo.svg")
      assert res.status == 200
      assert [ct] = get_resp_header(res, "content-type")
      assert ct =~ "image/svg+xml"
      assert [csp] = get_resp_header(res, "content-security-policy")
      assert csp =~ "sandbox"
    after
      System.delete_env("GLOBE_LOGOS_DIR")
      File.rm_rf!(dir)
    end
  end
end
