Feature: Objects in a bucket
  Every scenario writes under a prefix of its own run, so reruns and parallel files do not collide.

  Background:
    Given set variable "p" to "<<unique()>>"

  Scenario: An uploaded object can be read back
    Given I upload "<<p>>/a.txt" with:
      """
      alpha
      """
    Then object "<<p>>/a.txt" should exist
    And object "<<p>>/a.txt" should contain "alph"
    When I download "<<p>>/a.txt" as "body"
    Then variable "body" should contain "alpha"

  Scenario: A prefix can be counted and cleared
    Given I upload "<<p>>/b/1.txt" with:
      """
      one
      """
    And I upload "<<p>>/b/2.txt" with:
      """
      two
      """
    Then there should be "2" objects under "<<p>>/b/"
    And objects under "<<p>>/b/" should contain "<<p>>/b/1.txt"
    When I delete all objects under "<<p>>/b/"
    Then there should be "0" objects under "<<p>>/b/"
    And object "<<p>>/b/1.txt" should not exist

  Scenario: An object is copied through the workspace
    Given I upload "<<p>>/c.txt" with:
      """
      gamma
      """
    When I save "<<p>>/c.txt" as "c.txt"
    And I upload saved file "c.txt" to "<<p>>/copy.txt"
    Then object "<<p>>/copy.txt" should equal:
      """
      gamma
      """

  Scenario: The bucket is not open to the world
    Given I upload "<<p>>/d.txt" with:
      """
      private
      """
    Then anonymous access to "<<p>>/d.txt" should be denied
    And a presigned url for "<<p>>/d.txt" with secret "wrong-secret" should be rejected
